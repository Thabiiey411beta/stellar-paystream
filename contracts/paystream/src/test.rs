#![cfg(test)]

use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{token, Address, Env};

const XLM: i128 = 10_000_000; // stroops per XLM
/// 2027-01-15 01:00:00 UTC — safely inside one UTC day for cap tests.
const T0: u64 = 1_800_000_000 - (1_800_000_000 % 86_400) + 3_600;

struct Fixture {
    env: Env,
    client: PaystreamClient<'static>,
    token: token::Client<'static>,
    owner: Address,
    payee: Address,
    keeper: Address,
}

fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|li| li.timestamp = T0);

    let owner = Address::generate(&env);
    let payee = Address::generate(&env);
    let keeper = Address::generate(&env);

    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let token = token::Client::new(&env, &sac.address());
    token::StellarAssetClient::new(&env, &sac.address()).mint(&owner, &(100_000 * XLM));

    let contract_id = env.register(Paystream, (owner.clone(), sac.address()));
    let client = PaystreamClient::new(&env, &contract_id);

    Fixture {
        env,
        client,
        token,
        owner,
        payee,
        keeper,
    }
}

fn advance(f: &Fixture, seconds: u64) {
    f.env
        .ledger()
        .with_mut(|li| li.timestamp += seconds);
}

#[test]
fn happy_path_deposit_create_execute() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let id = f
        .client
        .create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(50 * XLM));
    assert_eq!(id, 0);
    assert_eq!(f.client.total_committed(), 50 * XLM);
    assert_eq!(f.client.available_balance(), 450 * XLM);
    assert!(f.client.is_due(&id));

    let paid = f.client.execute_due(&f.keeper, &id);
    assert_eq!(paid, 10 * XLM);
    assert_eq!(f.token.balance(&f.payee), 10 * XLM);

    advance(&f, 60);
    let paid = f.client.execute_due(&f.keeper, &id);
    assert_eq!(paid, 10 * XLM);
    assert_eq!(f.token.balance(&f.payee), 20 * XLM);

    let s = f.client.get_schedule(&id);
    assert_eq!(s.payments_made, 2);
    assert_eq!(s.paid_total, 20 * XLM);
    assert_eq!(s.next_due_at, T0 + 120);
    assert!(s.active);
    assert_eq!(f.client.total_committed(), 30 * XLM);
    assert_eq!(f.client.vault_balance(), 480 * XLM);
    assert_eq!(f.client.daily_spent_today(), 20 * XLM);
}

#[test]
fn per_payment_cap_reverts() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let result = f
        .client
        .try_create_schedule(&f.payee, &(101 * XLM), &60, &T0, &(101 * XLM));
    assert_eq!(result, Err(Ok(Error::AmountExceedsPerPaymentCap)));
}

#[test]
fn budget_cap_reverts() {
    let f = setup();
    f.client.deposit(&(2_000 * XLM));
    let result = f
        .client
        .try_create_schedule(&f.payee, &(100 * XLM), &60, &T0, &(1_001 * XLM));
    assert_eq!(result, Err(Ok(Error::BudgetExceedsCap)));
}

#[test]
fn budget_below_payment_reverts() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let result = f
        .client
        .try_create_schedule(&f.payee, &(50 * XLM), &60, &T0, &(40 * XLM));
    assert_eq!(result, Err(Ok(Error::BudgetBelowPayment)));
}

#[test]
fn period_out_of_range_reverts() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let too_short = f
        .client
        .try_create_schedule(&f.payee, &(10 * XLM), &59, &T0, &(50 * XLM));
    assert_eq!(too_short, Err(Ok(Error::PeriodOutOfRange)));
    let too_long = f.client.try_create_schedule(
        &f.payee,
        &(10 * XLM),
        &(366 * 86_400),
        &T0,
        &(50 * XLM),
    );
    assert_eq!(too_long, Err(Ok(Error::PeriodOutOfRange)));
}

#[test]
fn start_in_past_reverts() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let result = f
        .client
        .try_create_schedule(&f.payee, &(10 * XLM), &60, &(T0 - 1), &(50 * XLM));
    assert_eq!(result, Err(Ok(Error::StartInPast)));
}

#[test]
fn overcommit_reverts() {
    let f = setup();
    f.client.deposit(&(100 * XLM));
    // Budget larger than the whole vault balance.
    let result = f
        .client
        .try_create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(101 * XLM));
    assert_eq!(result, Err(Ok(Error::InsufficientVaultBalance)));
    // First schedule commits 60; a second committing 41 more exceeds 100.
    f.client
        .create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(60 * XLM));
    let result = f
        .client
        .try_create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(41 * XLM));
    assert_eq!(result, Err(Ok(Error::InsufficientVaultBalance)));
}

#[test]
fn not_due_reverts() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let id = f
        .client
        .create_schedule(&f.payee, &(10 * XLM), &60, &(T0 + 600), &(50 * XLM));
    assert_eq!(
        f.client.try_execute_due(&f.keeper, &id),
        Err(Ok(Error::PaymentNotDue))
    );
    // After one payment, an immediate second call is not due either:
    // one execution pays exactly one period.
    advance(&f, 600);
    f.client.execute_due(&f.keeper, &id);
    assert_eq!(
        f.client.try_execute_due(&f.keeper, &id),
        Err(Ok(Error::PaymentNotDue))
    );
}

#[test]
fn catch_up_pays_one_period_only() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let id = f
        .client
        .create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(200 * XLM));
    advance(&f, 10 * 60); // ten periods elapse with no keeper
    let paid = f.client.execute_due(&f.keeper, &id);
    assert_eq!(paid, 10 * XLM);
    let s = f.client.get_schedule(&id);
    assert_eq!(s.payments_made, 1);
    assert_eq!(s.next_due_at, T0 + 60);
    // Still due (behind schedule), so the keeper may call again — but each
    // call is one capped period, never a burst.
    assert!(f.client.is_due(&id));
}

#[test]
fn partial_final_payment_completes_schedule() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let id = f
        .client
        .create_schedule(&f.payee, &(30 * XLM), &60, &T0, &(50 * XLM));
    assert_eq!(f.client.execute_due(&f.keeper, &id), 30 * XLM);
    advance(&f, 60);
    assert_eq!(f.client.execute_due(&f.keeper, &id), 20 * XLM);
    let s = f.client.get_schedule(&id);
    assert!(!s.active);
    assert_eq!(s.paid_total, 50 * XLM);
    assert_eq!(f.client.total_committed(), 0);
    advance(&f, 60);
    assert_eq!(
        f.client.try_execute_due(&f.keeper, &id),
        Err(Ok(Error::ScheduleNotActive))
    );
}

#[test]
fn daily_cap_enforced_and_resets_next_day() {
    let f = setup();
    f.client.deposit(&(1_000 * XLM));
    let id = f
        .client
        .create_schedule(&f.payee, &(100 * XLM), &60, &T0, &(1_000 * XLM));
    // Five payments of 100 XLM reach the 500 XLM daily cap exactly.
    for i in 0..5 {
        if i > 0 {
            advance(&f, 60);
        }
        assert_eq!(f.client.execute_due(&f.keeper, &id), 100 * XLM);
    }
    assert_eq!(f.client.daily_spent_today(), 500 * XLM);
    advance(&f, 60);
    assert_eq!(
        f.client.try_execute_due(&f.keeper, &id),
        Err(Ok(Error::DailyCapExceeded))
    );
    // Next UTC day: the cap resets and payment flows again.
    advance(&f, 86_400);
    assert_eq!(f.client.execute_due(&f.keeper, &id), 100 * XLM);
    assert_eq!(f.client.daily_spent_today(), 100 * XLM);
}

#[test]
fn cancel_releases_committed_and_withdraw_limits() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let id = f
        .client
        .create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(300 * XLM));
    // Only the uncommitted 200 may leave.
    assert_eq!(
        f.client.try_withdraw(&(201 * XLM)),
        Err(Ok(Error::WithdrawExceedsAvailable))
    );
    f.client.withdraw(&(200 * XLM));
    assert_eq!(f.client.vault_balance(), 300 * XLM);
    // Cancelling releases the commitment; the rest can be withdrawn.
    f.client.cancel_schedule(&id);
    assert_eq!(f.client.total_committed(), 0);
    assert_eq!(f.client.available_balance(), 300 * XLM);
    f.client.withdraw(&(300 * XLM));
    assert_eq!(f.client.vault_balance(), 0);
    // A cancelled schedule cannot execute or be cancelled again.
    assert_eq!(
        f.client.try_execute_due(&f.keeper, &id),
        Err(Ok(Error::ScheduleNotActive))
    );
    assert_eq!(
        f.client.try_cancel_schedule(&id),
        Err(Ok(Error::ScheduleNotActive))
    );
}

#[test]
fn pause_blocks_execute_until_unpaused() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let id = f
        .client
        .create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(50 * XLM));
    f.client.pause();
    assert!(f.client.is_paused());
    assert_eq!(
        f.client.try_execute_due(&f.keeper, &id),
        Err(Ok(Error::ContractPaused))
    );
    f.client.unpause();
    assert_eq!(f.client.execute_due(&f.keeper, &id), 10 * XLM);
}

#[test]
fn permissionless_keeper_executes() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let id = f
        .client
        .create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(50 * XLM));
    // A bystander who is neither owner nor payee can execute.
    let bystander = Address::generate(&f.env);
    assert_eq!(f.client.execute_due(&bystander, &id), 10 * XLM);
    assert_eq!(f.token.balance(&f.payee), 10 * XLM);
    assert_eq!(f.token.balance(&bystander), 0);
}

#[test]
fn due_schedule_ids_and_reads() {
    let f = setup();
    f.client.deposit(&(500 * XLM));
    let due_id = f
        .client
        .create_schedule(&f.payee, &(10 * XLM), &60, &T0, &(50 * XLM));
    let _later_id = f
        .client
        .create_schedule(&f.payee, &(10 * XLM), &60, &(T0 + 3_600), &(50 * XLM));
    assert_eq!(f.client.schedule_count(), 2);
    let due = f.client.due_schedule_ids(&10);
    assert_eq!(due.len(), 1);
    assert_eq!(due.get(0), Some(due_id));
    assert!(f.client.is_due(&due_id));
    assert!(!f.client.is_due(&1));
    assert_eq!(
        f.client.caps(),
        (MAX_PER_PAYMENT, MAX_PER_DAY, MAX_TOTAL_BUDGET, MIN_PERIOD, MAX_PERIOD)
    );
    assert_eq!(f.client.owner(), f.owner);
}

#[test]
fn zero_amount_reverts() {
    let f = setup();
    assert_eq!(f.client.try_deposit(&0), Err(Ok(Error::ZeroAmount)));
    f.client.deposit(&(500 * XLM));
    assert_eq!(
        f.client.try_create_schedule(&f.payee, &0, &60, &T0, &(50 * XLM)),
        Err(Ok(Error::ZeroAmount))
    );
    assert_eq!(f.client.try_withdraw(&0), Err(Ok(Error::ZeroAmount)));
}

#[test]
fn schedule_not_found_reverts() {
    let f = setup();
    assert_eq!(
        f.client.try_get_schedule(&99),
        Err(Ok(Error::ScheduleNotFound))
    );
    assert_eq!(
        f.client.try_execute_due(&f.keeper, &99),
        Err(Ok(Error::ScheduleNotFound))
    );
    assert!(!f.client.is_due(&99));
}
