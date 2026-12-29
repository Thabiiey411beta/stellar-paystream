# DoraHacks Build 54446 — submission text edit (paste-ready)

Prepared 29 Dec 2026. Deadline Fri 1 Jan 2027 19:00 SAST.
Replace https://thabiiey411beta.github.io/stellar-paystream/web/ with the deployed dashboard URL before
pasting. Parent/Newton edits the build; may need a sign-in code.

## Tagline

Scheduled payroll that can't overspend — Soroban vault, hard on-chain
caps, permissionless keeper. Live on Stellar testnet, watch it without
a wallet: https://thabiiey411beta.github.io/stellar-paystream/web/

## Long description (paste as-is)

Most agent-payment entries cap what an agent may spend. Stellar
Paystream solves the other half: paying people on schedule — payroll,
retainers, vesting — inside hard caps the chain enforces, so the
executor needs no trust at all.

The owner funds a Soroban vault and creates schedules (payee, amount,
period, budget). Anyone may execute a due payment — a permissionless
keeper — but the contract fails closed: at most 100 XLM per payment,
500 XLM per day across all schedules, 1,000 XLM per schedule budget,
committed budgets never exceed the vault balance, and each execution
pays exactly one period (no catch-up draining). A compromised keeper
key can at worst pay a due payment on time. It can never overspend,
redirect, or accelerate.

See it live, no wallet or setup: https://thabiiey411beta.github.io/stellar-paystream/web/
(read-only dashboard reading testnet RPC in your browser — vault
balance, caps, schedules, recent events). Contract:
CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV on Stellar
testnet (native XLM via its Stellar Asset Contract; the contract is
token-agnostic, so USDC is the mainnet payroll case).

Receipts, not claims. Schedule 0 completed five keeper payments
(50/50 XLM). Fresh keeper payment 29 Dec 2026:
6aa602defae8fab89aa2aff461c773e324d936e5b51cf6707b94e43eb7b349c6
(10 XLM, fee 0.0095584 XLM, about a tenth of a cent). Schedule 2
still has 10 XLM due — run the keeper from the README and it pays in
front of you. Refusals proven against the live contract
(`npm run attack-lab`, simulation only): 101 XLM/payment reverts
AmountExceedsPerPaymentCap, overcommit reverts
InsufficientVaultBalance, double-paying a completed schedule reverts
ScheduleNotActive, executing while paused reverts ContractPaused,
executing early reverts PaymentNotDue. Full table in the README.
Every state change emits an event; `npm run history` prints the audit
trail. 17/17 contract tests pass.

Built on the organiser's stated versions: Protocol 30, Stellar CLI
30.0.1, Soroban Rust SDK 30.0.0, JavaScript SDK 17.4.0.

Honest status: testnet only, friendbot XLM, no mainnet deployment, no
users, no revenue. Caps are compile-time constants sized for the
demo; production would parameterise them per vault and add an
allowlist/mandate layer. The concept was first prototyped in Solidity
for a different hackathon in early Dec 2026 (never submitted); this
Soroban implementation is new code written for Stellar Hacks.

Repo: https://github.com/Thabiiey411beta/stellar-paystream
Demo (2:01, testnet-labelled): https://youtu.be/2Cmo-LCZOtg

## X post draft (Newton approval required, do not post yet)

Payroll that can't overspend, live on Stellar testnet.

Paystream pays schedules on time via a permissionless keeper, hard
caps enforced on-chain: 100 XLM/payment, 500/day.

Watch it live, no wallet needed: https://thabiiey411beta.github.io/stellar-paystream/web/
Build: https://dorahacks.io/build/54446
