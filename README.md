# Stellar Paystream

**Scheduled payments with on-chain caps — a payroll vault that can't overspend.**

The owner funds a Soroban vault and creates payment schedules (payee, amount,
period, budget). Anyone may execute a due payment — a permissionless keeper —
but the contract enforces hard caps fail-closed, so the keeper needs no trust:

| Cap | Value (testnet demo) | Enforced |
| --- | --- | --- |
| Max per payment | 100 XLM | at schedule creation |
| Max per day (all schedules) | 500 XLM | at every execution |
| Max per schedule budget | 1,000 XLM | at schedule creation |
| Committed ≤ vault balance | always | at creation and withdrawal |
| One period per execution | always | no catch-up draining |
| Period range | 60s – 365 days | at schedule creation |

A compromised or buggy keeper can at worst pay a due payment on time. It can
never overspend, redirect funds, accelerate beyond one period per call, or
touch committed money. Every state change emits an event — the audit trail is
on-chain.

**Status: live on Stellar testnet.** Testnet XLM only (friendbot-funded); no
real money anywhere. Built for Stellar Hacks: Full Orbit (DoraHacks), Dec 2026.

**Organiser version alignment (Full Orbit Resources page):** Protocol 30 ·
Stellar CLI **30.0.1** (pinned) · Soroban Rust SDK **30.0.0**
(`Cargo.lock`) · JavaScript SDK **17.4.0** (exact pin in
`agent/package.json`). Keeper retested against the live testnet contract on
JS SDK 17.4.0 on 24 Dec 2026 (dry-run simulation, nothing sent).

Install the pinned CLI:

```bash
cargo install --locked stellar-cli@30.0.1
stellar --version   # stellar 30.0.1
```

## Judge path (30 seconds)

1. Open the live read-only dashboard (no wallet, no keys, reads testnet
   RPC in your browser): **https://thabiiey411beta.github.io/stellar-paystream/web/**
   Vault balance, caps, schedules and recent events, refreshing live.
2. Open the live contract:
   https://lab.stellar.org/r/testnet/contract/CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV
3. Or run the one demo command in [Run it](#run-it-one-demo-command) below
   (any friendbot-funded testnet account works as keeper).
   Expected output: JSON-lines logs starting with `keeper_start`, then an
   `executed` line per due schedule with `amountStroops` and `txHash`
   (or `skipped` with the contract's revert reason if nothing is due).
   `npm run dry-run` simulates only and sends nothing.
   `npm run attack-lab` replays every refusal in the table below against
   the live contract (simulation only, no secret needed).

## Live testnet proof

- **Contract:** `CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV`
  ([Stellar Lab](https://lab.stellar.org/r/testnet/contract/CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV))
- **Token:** native XLM via its Stellar Asset Contract
  `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
  (the contract is token-agnostic — USDC is the mainnet payroll case)
- **Owner:** `GC7LDLVU2Z5LWISC7EMSL3LWKNTOPIQGRBB7FTU2Z2KSIBLPXS6RYX2Y`
- **Keeper:** `GDK7VDC2CWU4J2HKBA4DCFF2T3QRDJQKCHFC6BNWVH65DODLR3Q4DAQ4`
- **Payee:** `GD3OLEITQ3LUMK6LOIGM26XKLNW5E5RQCTQBHFKMHXILLH44VDWIFLW2`

Transactions (stellar.expert testnet explorer):

| Step | Tx |
| --- | --- |
| WASM upload | `1af04244838ea1b88a6510826da2381497bd9875526862a8bda8643bb365d252` |
| Deploy (constructor: owner + XLM SAC) | `c00ff3285e500b98dc45ef52b702b638e1664e00ec57b212408021958d7c4b01` |
| Deposit 500 XLM | `bf6dc6d8bf8956a5d60453b76f864eed130420e50e21e1e269ed28c08e3ad3d4` |
| Deposit 500 XLM | `b8e30a167121b73f762c624e85127a81317c42baf99ad63bc4e16391b2fe3969` |
| Create schedule 0 (10 XLM / 60s, budget 50) | `896161fe7affdbf872eb503af8dcc7dffed1518754d9fd992794c1b1d506db60` |
| Keeper payment 1 | `3b701e5bb0f24bfb9c623675a9c0e8cb2969264f207d438b2ac9601a89d3746e` |
| Keeper payment 2 | `f3731dbcfc7035466d369a1b0bde597279f47e5341467ceb139b47fde731a389` |
| Keeper payment 3 (TypeScript agent) | `3e1b90e7d55b8d0b91c73f94c1fff0d9ff0a40df58b20828c0cc31baf0b41279` |
| Keeper payments 4–5, schedule 0 completed (50/50 XLM) | `1ac64a0a1e989c37939e64c15fbfaf725f2702d6b343b6654b189050a4692b65` |
| Create schedule 2 (10 XLM / 60s, budget 30 — run the keeper to pay it) | `a857d37dd5212e7a5ac8de320f09ba2ed6af0b091ccc2923b8b112c57e3a0344` |
| Cancel schedule 1 (451 XLM released) | `1e64e40b88361bb68f549362232db87ffb961c44260c6b9b3e4d2142bc889b27` |
| Keeper payment, schedule 2 (29 Dec 2026, fresh receipt) | `6aa602defae8fab89aa2aff461c773e324d936e5b51cf6707b94e43eb7b349c6` |

Schedule 2 still has 10 XLM of its 30 XLM budget left and is due — run
the keeper and it pays in front of you.

## Attack lab — refusals proven against the live contract

Every row was simulated against the deployed testnet contract on
29 Dec 2026 (`cd agent && CONTRACT_ID=CB5H... npm run attack-lab`,
simulation only, nothing sent, no secret needed) unless marked live tx
or unit test. The contract fails closed on all of them:

| Attack / invalid call | Result |
| --- | --- |
| Create schedule at 101 XLM/payment (cap 100) | refused `AmountExceedsPerPaymentCap` (#2) |
| Create schedule with 1,001 XLM budget (cap 1,000) | refused `BudgetExceedsCap` (#3) |
| Commit more than the vault holds | refused `InsufficientVaultBalance` (#7) |
| Period 30s (min 60s) | refused `PeriodOutOfRange` (#5) |
| Start time in the past | refused `StartInPast` (#6) |
| Execute completed schedule 0 again (double-pay) | refused `ScheduleNotActive` (#9) |
| Execute nonexistent schedule 99 | refused `ScheduleNotFound` (#8) |
| Withdraw more than uncommitted balance | refused `WithdrawExceedsAvailable` (#12) |
| Deposit zero | refused `ZeroAmount` (#1) |
| Execute while owner-paused | refused `ContractPaused` (#13) — live: pause tx `cddabf96…0164`, simulation refused, unpause tx `fbac1447…9ee`, `is_paused` verified false after |
| Execute before due time | refused `PaymentNotDue` (#10) — live: future schedule created `e79d1f86…eda`, simulation refused, schedule cancelled `0f6fe024…c98` |
| Spend past 500 XLM/day across schedules | refused `DailyCapExceeded` (#11) — unit test `daily_cap_enforced_and_resets_next_day` (proving it live would burn 500 testnet XLM of demo state) |

## Cost per payment (measured)

From the 29 Dec 2026 keeper receipt above (ledger 6,503,099):

| Item | Cost |
| --- | --- |
| Fee charged for one `execute_due` | 95,584 stroops = 0.0095584 XLM |
| In USD (estimate, XLM $0.1102 on 29 Dec 2026) | ≈ $0.0011 per payment |
| 30 payments/month payroll run (estimate) | ≈ 0.29 XLM ≈ $0.03/month in fees |

Estimate only: testnet fees do not predict mainnet fees, and the XLM
price moves. The point stands either way — a capped payroll run costs
fractions of a cent per payment in network fees.

## Run it (one demo command)

You need Node 20+ and any funded testnet account to act as keeper
(friendbot gives 10,000 testnet XLM free):

```bash
stellar keys generate my-keeper --network testnet
curl "https://friendbot.stellar.org/?addr=$(stellar keys address my-keeper)"
```

Then:

```bash
cd agent && npm install
CONTRACT_ID=CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV \
KEEPER_SECRET=$(stellar keys secret my-keeper) \
npm start
# dashboard: http://localhost:8788  (keeper loop runs alongside)
```

Other modes: `npm run once` (one keeper pass), `npm run dry-run`
(simulate only), `npm run history` (contract event audit trail as JSON lines).
Env vars: `CONTRACT_ID`, `KEEPER_SECRET` (required); `RPC_URL`
(default `https://soroban-testnet.stellar.org`), `NETWORK_PASSPHRASE`,
`POLL_MS`, `PORT` (optional). See `agent/.env.example`. Never commit a secret.

> Sandbox note: if your network egress goes through a proxy the stellar CLI
> can't use, `scripts/rpc-proxy.py` forwards a loopback port to the testnet
> RPC via curl; point `RPC_URL` / `--rpc-url` at `http://127.0.0.1:26660`.

## Tests

```bash
cargo test -p paystream   # 17 tests: caps, daily reset, catch-up, pause, ...
```

17/17 passing. Coverage: happy path, per-payment/budget caps, budget below
one payment, period bounds, start-in-past, overcommitment (single and
cumulative), not-due, one-period-per-execution catch-up, partial final
payment, daily cap at exactly 500 XLM and next-day reset, cancel/withdraw
limits, pause/unpause, permissionless third-party keeper, due listing, reads.

## Deploy your own

```bash
stellar contract build
stellar contract deploy \
  --wasm target/wasm32v1-none/release/paystream.wasm \
  --source <your-testnet-identity> --network testnet \
  -- --owner <G...> --token <token-contract-id>
```

Requires Rust stable + `wasm32v1-none` target and Stellar CLI **30.0.1**
(pinned; install command above), Soroban Rust SDK 30.0.0, Protocol 30.
WASM is ~13 KB.

## How it works

- `contracts/paystream` — Soroban contract (Rust, soroban-sdk 30).
  Owner-only: `deposit`, `create_schedule`, `cancel_schedule`, `withdraw`
  (uncommitted funds only), `pause`/`unpause` (pause blocks execution only).
  Permissionless: `execute_due(executor, schedule_id)` — pays exactly one
  period (partial final payment allowed), enforces the daily cap.
  Reads: `caps`, `get_schedule`, `due_schedule_ids`, `vault_balance`,
  `total_committed`, `available_balance`, `daily_spent_today`, …
  Checked arithmetic throughout; custom error enum; TTL bumps on writes.
- `agent/` — TypeScript keeper + dashboard (`@stellar/stellar-sdk` 17.4.0,
  exact pin).
  Polls `due_schedule_ids`, simulates each execution (a simulation error
  means the contract would revert — nothing is sent), then signs and sends.
  JSON-lines logs. Serves the dashboard at `/` and state at `/api/state`.
- `web/` — static read-only dashboard reading testnet RPC directly in
  the browser (no backend, no secrets); deployable as-is to any static
  host (`vercel.json` included). The keeper also serves it locally.
- `scripts/proof-loop.sh` — the exact live testnet proof sequence.
- `scripts/rpc-proxy.py` — loopback RPC proxy for proxied sandboxes.

## Who it's for

- **Payroll, retainers, vesting** in stablecoins: fund once, schedules pay
  themselves, caps bound the blast radius of any key compromise.
- **AI-agent spending policies**: give an agent a keeper key, not the vault.
  The caps are the policy — per-payment, per-day, per-budget — enforced by
  the chain, not by the agent's good behaviour.
- **Subscriptions and allowances** where the payer wants a hard ceiling.

## Honest status

- Testnet only. No mainnet deployment, no real XLM, no users, no revenue.
- Caps are compile-time constants sized for the testnet demo (100/500/1,000
  XLM); a production deployment would parameterise them per vault.
- The concept (capped scheduled payments + permissionless keeper) was first
  prototyped as "Aevum Paystream" in Solidity for a different hackathon in
  early Dec 2026; that build was never submitted. This Soroban
  implementation is new code written for Stellar Hacks.
- Known limits: single owner, single token per vault, daily cap resets on
  UTC day boundaries, no keeper fee/incentive yet.

## License

MIT — see `LICENSE`.
