# AGENTS.md — Stellar Paystream

Run instructions for judges and agents. Testnet only; no real money.

Version alignment (Full Orbit Resources): Protocol 30 · Stellar CLI 30.0.1
(pinned: `cargo install --locked stellar-cli@30.0.1`) · Soroban Rust SDK
30.0.0 · JavaScript SDK 17.4.0 (exact pin in `agent/package.json`).
Judge path: open the contract link below, run the one demo command, expect
`keeper_start` then `executed`/`skipped` JSON-lines logs and the dashboard
at http://localhost:8788. `npm run dry-run` simulates only.

## One demo command

```bash
cd agent && npm install
CONTRACT_ID=CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV \
KEEPER_SECRET=<any funded testnet secret key> \
npm start
# dashboard http://localhost:8788 ; keeper loop executes due payments
```

Get a free funded testnet keeper account:

```bash
stellar keys generate my-keeper --network testnet
curl "https://friendbot.stellar.org/?addr=$(stellar keys address my-keeper)"
stellar keys secret my-keeper   # use as KEEPER_SECRET; never commit it
```

## Verify without running anything

- Contract: `CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV`
  on Stellar testnet (Stellar Lab / stellar.expert testnet explorer).
- Deploy tx: `c00ff3285e500b98dc45ef52b702b638e1664e00ec57b212408021958d7c4b01`
- Full tx table and cap-rejection proofs: `README.md`.
- Audit trail: `cd agent && CONTRACT_ID=... KEEPER_SECRET=... npm run history`

## Tests

```bash
cargo test -p paystream    # 17 tests, all passing
cd agent && npm run typecheck
```

## Layout

- `contracts/paystream/src/lib.rs` — Soroban contract (caps, schedules, keeper execution)
- `contracts/paystream/src/test.rs` — 17 unit tests
- `agent/src/keeper.ts` — permissionless keeper client (simulate → send)
- `agent/src/cli.ts` — keeper loop + dashboard server (`--once`, `--dry-run`, `history`)
- `web/index.html` — dashboard UI
- `scripts/proof-loop.sh` — live testnet proof sequence
- `scripts/rpc-proxy.py` — loopback RPC proxy for proxied sandboxes

## Env vars (no secrets in repo)

`CONTRACT_ID`, `KEEPER_SECRET` required. `RPC_URL`, `NETWORK_PASSPHRASE`,
`POLL_MS`, `PORT` optional. See `agent/.env.example`.
