# Stellar Full Orbit — competitor report (29 Dec 2026)

Research only. Deadline extended to Fri 1 Jan 2027 19:00 SAST. $10,000 XLM,
top 10 (3,000/2,000/1,250/1,000/750/400x5). Judging: working product 30,
innovation 25, market fit 25, code quality 20. Field ~1,771 builds.

Method limit: DoraHacks builds list is not indexed publicly; sample is from
public GitHub/web search for Full Orbit entries. Competitor claims below are
their README claims, unverified by us unless stated. Sample is biased toward
entries with public repos and good READMEs — i.e. toward the top of the field,
which is the right comparison for a top-10 bar.

## The field's centre of gravity

The 2026 "mixtape" framing (x402 agent payments, smart accounts, ZK,
cross-chain, RWAs) pulled entries toward **AI-agent spending guardrails**.
That is our neighbourhood, and it is crowded: at least five sampled entries
are capped agent vaults. Scheduled payroll specifically is rarer; capped
agent spending is not.

## Direct / near rivals sampled

| Entry | One-liner | Proof claimed | Presentation |
| --- | --- | --- | --- |
| Stellar Policy Pay | USDC agent vault, per-payment/weekly/lifetime caps, allowlist, written mandate, GenLayer verdict, x402, CCTP funding, passkeys, Telegram | Hosted workspace, Circle USDC testnet, live-verified dossier | Very strong: production workspace, explorer, dossier |
| OrbitGuard | Spending-policy vault, allowlist, escrow, x402 guard, MCP server | Testnet contract, live receipts, attack-interception simulations in browser, zero-backend control plane, 90s video | Very strong: live interactive judge path, no keys needed |
| OrbitMeter | x402 allowance vault, per-call/budget caps, expiry, kill-switch, on-chain receipts | Live testnet contract, event stream | Strong |
| AgentVaultStellar | Agent vault, per-payment cap, allowlist, daily budget, kill switch | Testnet contract, scripted "fooled agent" demo | Good: honest limits, blog write-up |
| TaskTill | Task-scoped budget envelopes for x402 agents | Contract not yet deployed at crawl | Weak proof, good idea |
| CrewPay | Invoice link auto-splitting stablecoin payment 70/20/10 atomically | Testnet proven via live site + Freighter, 4 tests, live demo | Good: live demo link |
| OrbitPay / Muxstream | Memo-less payment links, revenue splits, CAP-0084 muxed addresses | Testnet contracts, 4 verified txs, live apps, demo video 2:15 | Strong: Protocol 30-native feature |
| Navline (DeFi) | Borrow USDC vs tokenised T-bill/stock shares, 31 Blend v2 pools, NAV oracle | Testnet, 30 tests, live app | Strong |
| PatchWork (AI) | Bounty marketplace where agents fix AI models, sealed tests, x402 entry | Testnet end-to-end, 37 tests, live site, verify-in-browser | Very strong |
| Veil (wallet) | Passkey smart wallet, agent daily limits, perps | Mainnet contracts, live web + Android | Very strong, pre-existing product |
| AgentVault (vwfest) | Sealed-bid agent marketplace, Groth16 proofs, ML-DSA-65 accounts, x402 USDC | Mainnet + testnet, real Circle USDC | Very strong technically |

## Paystream head-to-head

Strengths vs sampled rivals:
- **Scheduling is genuinely differentiated.** Rivals cap agent-initiated
  spends; Paystream pays on a schedule with a permissionless keeper.
  Payroll/vesting/retainers is a clearer market-fit story than another
  agent allowance vault.
- Proof receipts: full tx table, cap rejections proven, 17/17 tests
  (more than CrewPay 4, comparable mid-field; PatchWork 37, Navline 30).
- Version alignment stated up top (Protocol 30, CLI 30.0.1, Rust 30.0.0,
  JS 17.4.0) — matches best rivals, beats most.
- Honest limits up front; judge path in README.

Gaps vs top sampled rivals:
1. **No live demo link.** Top rivals give a hosted app a judge can click
   with zero setup (CrewPay, OrbitPay, OrbitGuard zero-backend plane,
   Veil). Ours needs clone + npm + keeper secret. This is the biggest
   working-product (30) leak.
2. **No allowlist / mandate / expiry** — rivals' policy surface is richer.
   Ours is caps + schedule only. Innovation (25) bleed.
3. **No x402 / 2026-mixtape hook.** Winners likely showcase what Stellar
   shipped in 2026; Paystream uses none of x402, smart accounts, ZK,
   cross-chain, CAP-0084. Innovation bleed.
4. **Testnet XLM only, no stablecoin demo.** Policy Pay/CrewPay demo USDC;
   payroll in XLM reads less like the real market. Market-fit bleed.
5. Demo video exists (2:01, unlisted) but rivals pair video with live app.
6. No traction, no X post, no users — same as most, but Veil/Policy Pay
   claim live usage.

## Ranked polish plan (score per hour, before 1 Jan 19:00)

1. **Hosted read-only dashboard link** (2-4h): deploy web/ dashboard reading
   testnet RPC directly, zero keys, showing vault/caps/schedules/receipts.
   Closes gap 1, biggest working-product gain.
2. **Fresh keeper receipt + attack-lab section** (1-2h): execute schedule 2
   payment fresh, add README table of refused attacks (over-cap, early
   re-execute, overcommit, paused) with error codes — Gnome winner pattern.
3. **Submission text edit** (30m): lead with payroll differentiation vs
   agent-vault crowd, add live link, fresh tx, version alignment line.
4. **Cost table** (1h): fee per execution in stroops/XLM from real txs.
5. **USDC testnet schedule proof** (2-3h, if trustline/faucet smooth):
   second schedule in testnet USDC; market-fit gain. Skip if friction.
6. **X post** (15m, Newton approval): traction + tester link.
7. Demo re-cut (2h): only after live link exists.
8. Mainnet deploy: NOT recommended. Cost small in XLM but real-money
   contract with compile-time caps, no audit; rivals on mainnet (Veil,
   AgentVault) have products/audits behind them. Newton decision only,
   exact cost to be quoted before any spend. Testnet is explicitly allowed.

## Honest odds

1,771 builds, 10 places. Most builds will be thin; the sampled top is
genuinely strong (mainnet, ZK, live products). Paystream as-is: credible
mid-field, top-10 unlikely (roughly 5-10%). With live dashboard link +
attack-lab receipts + sharper submission text: plausible 6th-10th contender
(roughly 15-25%). Top 5 would need a mixtape hook we cannot build safely
in 3 days. Estimates, not promises.

## Recommendation

Do items 1-3 and 6 (about half a day), then stop. Do not chase x402/ZK
scope creep or mainnet. The win condition is a judge clicking one link,
seeing live capped payroll execute, and reading refusal receipts.
