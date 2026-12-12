# Stellar Hacks: Full Orbit — submission pack

Prepared 12 Dec 2026. **Do not file before submissions open: Mon 14 Dec 2026
18:00 SAST.** Deadline Tue 29 Dec 2026 22:00 SAST. The parent agent files the
DoraHacks form (or Newton); this file is the exact text to use.

## Verified rules (12 Dec 2026, search + mirror; re-verify in live browser before filing)

- Organiser: Stellar Development Foundation. Prize pool $10,000 paid in XLM,
  top 10: 1st $3,000 · 2nd $2,000 · 3rd $1,250 · 4th $1,000 · 5th $750 ·
  6th–10th $400 each.
- Pre-registration opened 10 Dec 2026 16:00 UTC. Submissions 14 Dec 16:00 UTC
  (18:00 SAST) → 29 Dec 20:00 UTC (22:00 SAST).
- No required theme, no required tech. Anything running on Stellar qualifies.
- Testnet or mainnet deployment acceptable; include contract IDs / tx hashes.
- Required: public open-source repo (GitHub/GitLab/Bitbucket) with full source
  and clear README; something that runs on Stellar; run instructions, env vars
  without secrets, one demo command in README or AGENTS.md (live link also
  works). Demo video optional. Be honest about unfinished/mocked parts.
- Judging /100: working product 30 · innovation 25 · market fit 25 ·
  code quality 20. Only work done during the hackathon is scored; anything
  judges cannot confirm counts as not done.
- Eligibility: individuals/teams 18+; solo entry allowed.
- Winner verification: Didit ID/selfie + W-9/W-8BEN within 14 days.
  Newton's stance: KYC-if-win **Yes**.

## Form fields

- **Project name:** Stellar Paystream
- **Tagline / short description:** Scheduled payments with on-chain caps — a
  Soroban payroll vault that can't overspend, executed by a permissionless keeper.
- **Track:** Open theme — payments
- **Repo:** (public GitHub URL — to be created/pushed before filing; local
  repo at `~/workspace/stellar-paystream/`, MIT)
- **Demo video:** `demo-video/stellar-paystream-demo.mp4` (upload unlisted,
  paste URL here; honestly labelled Stellar testnet)
- **Live deployment:** Stellar testnet contract
  `CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV`
  (https://lab.stellar.org/r/testnet/contract/CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV)
- **Contacts:** Telegram Newton_grind · WhatsApp +27680661013 ·
  X https://x.com/Newton_crypt · South Africa · KYC-if-win: Yes

## Long description (paste as-is)

Stellar Paystream is a scheduled-payments vault on Soroban with hard caps
enforced on-chain: at most 100 XLM per payment, 500 XLM per day across all
schedules, and 1,000 XLM per schedule budget. Committed budgets can never
exceed the vault balance, each execution pays exactly one period (no catch-up
draining), and execution is permissionless — anyone may run the keeper, but
nobody can overspend, redirect, or accelerate payments. A compromised keeper
key can at worst pay a due payment on time.

It is live on Stellar testnet today. Contract
CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV (native XLM via its
Stellar Asset Contract; the contract is token-agnostic, so USDC is the mainnet
payroll case). The full loop is proven on-chain: two 500 XLM deposits, schedule
0 created (10 XLM every 60s, 50 XLM budget) and completed with five keeper
payments, and a TypeScript keeper agent that polls due schedules, simulates
each execution, and only then sends it. Cap rejections are proven too:
re-executing early reverts PaymentNotDue, a 101 XLM schedule reverts
AmountExceedsPerPaymentCap, and a budget exceeding the vault balance reverts
InsufficientVaultBalance. Every state change emits an event, so the audit
trail is on-chain and readable with one command (`npm run history`). A
dashboard shows live vault state, caps, and schedules.

Who it's for: payroll, retainers, and vesting in stablecoins — fund once and
schedules pay themselves inside a hard ceiling — and spending policies for AI
agents, where the caps are the policy and the chain enforces them, not the
agent's good behaviour.

Honest status: testnet only, friendbot XLM, no mainnet deployment, no users,
no revenue. Caps are compile-time constants sized for the demo. The concept
was first prototyped in Solidity for a different hackathon in early Dec 2026
(never submitted); this Soroban implementation is new code written for
Stellar Hacks. 17/17 contract tests pass. One demo command runs the keeper
and dashboard (see README/AGENTS.md).

## Remaining before filing

1. Create public GitHub repo + push (parent/browser step; App token can't
   create repos — browser create + MCP snapshot push is the known route).
2. Upload demo video unlisted; paste URL above.
3. Re-verify rules on the live DoraHacks page in the browser (detail page
   returned HTTP 405 to text fetch on 12 Dec; facts above are from search +
   mirror).
4. File the form between 14 Dec 18:00 and 29 Dec 22:00 SAST. Optionally run
   the keeper once just before filing so schedule 2 shows a fresh payment.
