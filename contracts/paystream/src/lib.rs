//! Stellar Paystream — scheduled, capped payments on Stellar (Soroban).
//!
//! The owner funds a vault and creates payment schedules (payee, amount per
//! period, period, start time, total budget). Anyone may execute a due
//! payment — the keeper is permissionless and holds no funds — but every
//! payment is capped fail-closed on-chain: max per payment, max per day,
//! total budget cap, and the vault can never commit more than it holds.
//! Every state change emits an event, so the full audit trail is readable
//! from on-chain logs.
//!
//! One execution pays exactly ONE period, even if several periods have
//! elapsed: the keeper simply calls again. That keeps the per-payment cap
//! meaningful under catch-up.
//!
//! Token-agnostic: the vault holds one Stellar Asset Contract token chosen
//! at deploy time (native XLM on testnet for the demo; a stablecoin such
//! as USDC is the mainnet payroll case). Amounts are in the token's
//! smallest unit (stroops for XLM, 7 decimals).
//!
//! Built for Stellar Hacks: Full Orbit (Dec 2026). Testnet only in this
//! deployment — no real money anywhere.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env, Vec,
};

/// Hard cap on a single payment: 100 XLM (in stroops).
pub const MAX_PER_PAYMENT: i128 = 100 * 10_000_000;
/// Hard cap on all payments in one UTC day: 500 XLM.
pub const MAX_PER_DAY: i128 = 500 * 10_000_000;
/// Hard cap on one schedule's total budget: 1,000 XLM.
pub const MAX_TOTAL_BUDGET: i128 = 1_000 * 10_000_000;
/// Shortest allowed period: 60 seconds (demo-friendly on testnet; a
/// mainnet payroll deployment would raise this to 1 day).
pub const MIN_PERIOD: u64 = 60;
/// Longest allowed period: 365 days.
pub const MAX_PERIOD: u64 = 365 * 24 * 60 * 60;

const DAY_SECONDS: u64 = 24 * 60 * 60;

/// TTL bump applied on writes so live state is not archived mid-demo:
/// extend when fewer than ~100k ledgers remain, out to ~1M ledgers.
const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND_TO: u32 = 1_000_000;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    ZeroAmount = 1,
    AmountExceedsPerPaymentCap = 2,
    BudgetExceedsCap = 3,
    BudgetBelowPayment = 4,
    PeriodOutOfRange = 5,
    StartInPast = 6,
    InsufficientVaultBalance = 7,
    ScheduleNotFound = 8,
    ScheduleNotActive = 9,
    PaymentNotDue = 10,
    DailyCapExceeded = 11,
    WithdrawExceedsAvailable = 12,
    ContractPaused = 13,
    Overflow = 14,
}


// ---- Events (the audit trail; every state change emits one) ----

#[contractevent]
pub struct Deposit {
    #[topic]
    pub from: Address,
    pub amount: i128,
    pub vault_balance: i128,
}

#[contractevent]
pub struct Withdraw {
    #[topic]
    pub to: Address,
    pub amount: i128,
    pub vault_balance: i128,
}

#[contractevent]
pub struct ScheduleCreated {
    #[topic]
    pub schedule_id: u64,
    #[topic]
    pub payee: Address,
    pub amount_per_period: i128,
    pub period: u64,
    pub start_at: u64,
    pub total_budget: i128,
}

#[contractevent]
pub struct PaymentExecuted {
    #[topic]
    pub schedule_id: u64,
    #[topic]
    pub payee: Address,
    #[topic]
    pub executor: Address,
    pub amount: i128,
    pub payments_made: u32,
    pub next_due_at: u64,
}

#[contractevent]
pub struct ScheduleCompleted {
    #[topic]
    pub schedule_id: u64,
    pub paid_total: i128,
}

#[contractevent]
pub struct ScheduleCancelled {
    #[topic]
    pub schedule_id: u64,
    pub unspent_budget: i128,
}

#[contractevent]
pub struct Paused {}

#[contractevent]
pub struct Unpaused {}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Schedule {
    pub payee: Address,
    pub amount_per_period: i128,
    pub period: u64,
    pub start_at: u64,
    pub next_due_at: u64,
    pub total_budget: i128,
    pub paid_total: i128,
    pub payments_made: u32,
    pub active: bool,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Owner,
    Token,
    TotalCommitted,
    NextScheduleId,
    Paused,
    Schedule(u64),
    DailySpent(u64),
}

#[contract]
pub struct Paystream;

#[contractimpl]
impl Paystream {
    /// Deploy-time setup: the vault owner and the single token it holds.
    pub fn __constructor(env: Env, owner: Address, token: Address) {
        let storage = env.storage().instance();
        storage.set(&DataKey::Owner, &owner);
        storage.set(&DataKey::Token, &token);
        storage.set(&DataKey::TotalCommitted, &0i128);
        storage.set(&DataKey::NextScheduleId, &0u64);
        storage.set(&DataKey::Paused, &false);
        storage.extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    }

    /// Fund the vault. Only the owner funds it, so the funding source is
    /// unambiguous.
    pub fn deposit(env: Env, amount: i128) -> Result<(), Error> {
        let owner = Self::owner(&env);
        owner.require_auth();
        if amount <= 0 {
            return Err(Error::ZeroAmount);
        }
        Self::token_client(&env).transfer(&owner, &env.current_contract_address(), &amount);
        let balance = Self::vault_balance(&env);
        Deposit {
            from: owner,
            amount,
            vault_balance: balance,
        }
        .publish(&env);
        Self::bump_instance(&env);
        Ok(())
    }

    /// Create a payment schedule. Fails closed: the vault must already
    /// hold the full budget, so a schedule can never promise money that
    /// isn't there.
    pub fn create_schedule(
        env: Env,
        payee: Address,
        amount_per_period: i128,
        period: u64,
        start_at: u64,
        total_budget: i128,
    ) -> Result<u64, Error> {
        Self::owner(&env).require_auth();
        if amount_per_period <= 0 {
            return Err(Error::ZeroAmount);
        }
        if amount_per_period > MAX_PER_PAYMENT {
            return Err(Error::AmountExceedsPerPaymentCap);
        }
        if total_budget > MAX_TOTAL_BUDGET {
            return Err(Error::BudgetExceedsCap);
        }
        if total_budget < amount_per_period {
            return Err(Error::BudgetBelowPayment);
        }
        if !(MIN_PERIOD..=MAX_PERIOD).contains(&period) {
            return Err(Error::PeriodOutOfRange);
        }
        let now = env.ledger().timestamp();
        if start_at < now {
            return Err(Error::StartInPast);
        }
        let committed = Self::total_committed(&env);
        let new_committed = committed
            .checked_add(total_budget)
            .ok_or(Error::Overflow)?;
        if new_committed > Self::vault_balance(&env) {
            return Err(Error::InsufficientVaultBalance);
        }

        let id = Self::next_schedule_id(&env);
        let schedule = Schedule {
            payee: payee.clone(),
            amount_per_period,
            period,
            start_at,
            next_due_at: start_at,
            total_budget,
            paid_total: 0,
            payments_made: 0,
            active: true,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Schedule(id), &schedule);
        env.storage().persistent().extend_ttl(
            &DataKey::Schedule(id),
            TTL_THRESHOLD,
            TTL_EXTEND_TO,
        );
        env.storage()
            .instance()
            .set(&DataKey::NextScheduleId, &(id + 1));
        env.storage()
            .instance()
            .set(&DataKey::TotalCommitted, &new_committed);
        Self::bump_instance(&env);

        ScheduleCreated {
            schedule_id: id,
            payee,
            amount_per_period,
            period,
            start_at,
            total_budget,
        }
        .publish(&env);
        Ok(id)
    }

    /// Execute one due payment. Permissionless: anyone (a keeper, the
    /// payee, a bystander) may call it; the executor only pays the
    /// transaction fee and holds no funds. Pays exactly one period,
    /// capped by the remaining budget and the daily cap. The final
    /// payment may be a partial period. Returns the amount paid.
    pub fn execute_due(env: Env, executor: Address, schedule_id: u64) -> Result<i128, Error> {
        executor.require_auth();
        if Self::is_paused(&env) {
            return Err(Error::ContractPaused);
        }
        let mut schedule = Self::load_schedule(&env, schedule_id)?;
        if !schedule.active {
            return Err(Error::ScheduleNotActive);
        }
        let now = env.ledger().timestamp();
        if now < schedule.next_due_at {
            return Err(Error::PaymentNotDue);
        }

        let remaining = schedule.total_budget - schedule.paid_total;
        let amount = schedule.amount_per_period.min(remaining);

        let day = now / DAY_SECONDS;
        let spent_today = Self::daily_spent(&env, day);
        let new_spent = spent_today.checked_add(amount).ok_or(Error::Overflow)?;
        if new_spent > MAX_PER_DAY {
            return Err(Error::DailyCapExceeded);
        }

        // Effects before the external call (checks-effects-interactions).
        schedule.paid_total += amount;
        schedule.payments_made += 1;
        schedule.next_due_at += schedule.period;
        let completed = schedule.paid_total == schedule.total_budget;
        if completed {
            schedule.active = false;
        }
        let payee = schedule.payee.clone();
        let payments_made = schedule.payments_made;
        let next_due_at = schedule.next_due_at;
        let paid_total = schedule.paid_total;

        env.storage()
            .persistent()
            .set(&DataKey::Schedule(schedule_id), &schedule);
        env.storage().persistent().extend_ttl(
            &DataKey::Schedule(schedule_id),
            TTL_THRESHOLD,
            TTL_EXTEND_TO,
        );
        let committed = Self::total_committed(&env) - amount;
        env.storage()
            .instance()
            .set(&DataKey::TotalCommitted, &committed);
        env.storage()
            .persistent()
            .set(&DataKey::DailySpent(day), &new_spent);
        env.storage().persistent().extend_ttl(
            &DataKey::DailySpent(day),
            TTL_THRESHOLD,
            TTL_EXTEND_TO,
        );
        Self::bump_instance(&env);

        Self::token_client(&env).transfer(&env.current_contract_address(), &payee, &amount);

        PaymentExecuted {
            schedule_id,
            payee,
            executor,
            amount,
            payments_made,
            next_due_at,
        }
        .publish(&env);
        if completed {
            ScheduleCompleted {
                schedule_id,
                paid_total,
            }
            .publish(&env);
        }
        Ok(amount)
    }

    /// Cancel a schedule. Its unspent budget is released back to the
    /// withdrawable pool.
    pub fn cancel_schedule(env: Env, schedule_id: u64) -> Result<(), Error> {
        Self::owner(&env).require_auth();
        let mut schedule = Self::load_schedule(&env, schedule_id)?;
        if !schedule.active {
            return Err(Error::ScheduleNotActive);
        }
        let unspent = schedule.total_budget - schedule.paid_total;
        schedule.active = false;
        env.storage()
            .persistent()
            .set(&DataKey::Schedule(schedule_id), &schedule);
        let committed = Self::total_committed(&env) - unspent;
        env.storage()
            .instance()
            .set(&DataKey::TotalCommitted, &committed);
        Self::bump_instance(&env);
        ScheduleCancelled {
            schedule_id,
            unspent_budget: unspent,
        }
        .publish(&env);
        Ok(())
    }

    /// Withdraw funds that are not committed to any active schedule.
    pub fn withdraw(env: Env, amount: i128) -> Result<(), Error> {
        let owner = Self::owner(&env);
        owner.require_auth();
        if amount <= 0 {
            return Err(Error::ZeroAmount);
        }
        if amount > Self::available_balance(&env) {
            return Err(Error::WithdrawExceedsAvailable);
        }
        Self::token_client(&env).transfer(&env.current_contract_address(), &owner, &amount);
        let balance = Self::vault_balance(&env);
        Withdraw {
            to: owner,
            amount,
            vault_balance: balance,
        }
        .publish(&env);
        Self::bump_instance(&env);
        Ok(())
    }

    /// Emergency stop for payments (management functions keep working).
    pub fn pause(env: Env) {
        Self::owner(&env).require_auth();
        env.storage().instance().set(&DataKey::Paused, &true);
        Self::bump_instance(&env);
        Paused {}.publish(&env);
    }

    pub fn unpause(env: Env) {
        Self::owner(&env).require_auth();
        env.storage().instance().set(&DataKey::Paused, &false);
        Self::bump_instance(&env);
        Unpaused {}.publish(&env);
    }

    // ---- Reads ----

    pub fn owner(env: &Env) -> Address {
        env.storage().instance().get(&DataKey::Owner).unwrap()
    }

    pub fn token(env: &Env) -> Address {
        env.storage().instance().get(&DataKey::Token).unwrap()
    }

    pub fn is_paused(env: &Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false)
    }

    pub fn schedule_count(env: &Env) -> u64 {
        Self::next_schedule_id(env)
    }

    pub fn get_schedule(env: &Env, schedule_id: u64) -> Result<Schedule, Error> {
        Self::load_schedule(env, schedule_id)
    }

    pub fn is_due(env: &Env, schedule_id: u64) -> bool {
        match Self::load_schedule(env, schedule_id) {
            Ok(s) => s.active && env.ledger().timestamp() >= s.next_due_at,
            Err(_) => false,
        }
    }

    /// Ids of due schedules, scanning in id order. Bounded by
    /// `max_results` so a keeper can page through a large schedule set
    /// without an unbounded loop.
    pub fn due_schedule_ids(env: &Env, max_results: u32) -> Vec<u64> {
        let mut found = Vec::new(env);
        let total = Self::next_schedule_id(env);
        let now = env.ledger().timestamp();
        let mut id = 0u64;
        while id < total && found.len() < max_results {
            if let Ok(s) = Self::load_schedule(env, id) {
                if s.active && now >= s.next_due_at {
                    found.push_back(id);
                }
            }
            id += 1;
        }
        found
    }

    /// Sum of the unspent budgets of all active schedules.
    pub fn total_committed(env: &Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalCommitted)
            .unwrap_or(0)
    }

    /// Funds the owner may withdraw right now (balance minus committed).
    pub fn available_balance(env: &Env) -> i128 {
        Self::vault_balance(env) - Self::total_committed(env)
    }

    pub fn vault_balance(env: &Env) -> i128 {
        Self::token_client(env).balance(&env.current_contract_address())
    }

    pub fn daily_spent_today(env: &Env) -> i128 {
        Self::daily_spent(env, env.ledger().timestamp() / DAY_SECONDS)
    }

    /// The hard caps, readable on-chain so judges and keepers can verify
    /// them without trusting the README:
    /// (max_per_payment, max_per_day, max_total_budget, min_period, max_period).
    pub fn caps(_env: &Env) -> (i128, i128, i128, u64, u64) {
        (
            MAX_PER_PAYMENT,
            MAX_PER_DAY,
            MAX_TOTAL_BUDGET,
            MIN_PERIOD,
            MAX_PERIOD,
        )
    }

    // ---- Internals ----

    fn token_client(env: &Env) -> token::Client<'_> {
        token::Client::new(env, &Self::token(env))
    }

    fn next_schedule_id(env: &Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::NextScheduleId)
            .unwrap_or(0)
    }

    fn load_schedule(env: &Env, schedule_id: u64) -> Result<Schedule, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Schedule(schedule_id))
            .ok_or(Error::ScheduleNotFound)
    }

    fn daily_spent(env: &Env, day: u64) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::DailySpent(day))
            .unwrap_or(0)
    }

    fn bump_instance(env: &Env) {
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    }
}

#[cfg(test)]
mod test;
