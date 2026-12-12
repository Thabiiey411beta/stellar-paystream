#!/bin/bash
# Stellar Paystream live testnet proof loop.
# Deposit -> create schedule -> keeper executes x2 -> on-chain negatives.
# Testnet only; friendbot XLM; no real money.
set -u
export PATH=$HOME/.local/bin:$PATH
CID=CB5HLOVSXX3W3YVBFWW5HTXRKU557YRXSH3ZXMHH75SUWB6ZL2SO7WSV
RPC=http://127.0.0.1:26660
PASS="Test SDF Network ; September 2015"
OWNER=GC7LDLVU2Z5LWISC7EMSL3LWKNTOPIQGRBB7FTU2Z2KSIBLPXS6RYX2Y
KEEPER=GDK7VDC2CWU4J2HKBA4DCFF2T3QRDJQKCHFC6BNWVH65DODLR3Q4DAQ4
PAYEE=GD3OLEITQ3LUMK6LOIGM26XKLNW5E5RQCTQBHFKMHXILLH44VDWIFLW2
XLM=10000000

invoke() { # source send fn args...
  local src="$1"; shift
  local send="$1"; shift
  stellar contract invoke --id "$CID" --source "$src" --rpc-url "$RPC" \
    --network-passphrase "$PASS" --send="$send" -- "$@" 2>&1
}

echo "=== caps (read) ==="
invoke paystream-owner no caps
echo "=== deposit 500 XLM (owner) ==="
invoke paystream-owner yes deposit --amount $((500 * XLM))
echo "=== create schedule: 10 XLM / 60s, budget 50 XLM, start in 30s ==="
START=$(( $(date +%s) + 30 ))
invoke paystream-owner yes create_schedule --payee "$PAYEE" \
  --amount_per_period $((10 * XLM)) --period 60 --start_at "$START" \
  --total_budget $((50 * XLM))
echo "=== waiting 35s for start ==="
sleep 35
echo "=== keeper execute_due 0 (payment 1) ==="
invoke paystream-keeper yes execute_due --executor "$KEEPER" --schedule_id 0
echo "=== NEGATIVE: execute again immediately (must revert PaymentNotDue) ==="
invoke paystream-keeper yes execute_due --executor "$KEEPER" --schedule_id 0
echo "=== NEGATIVE: create over per-payment cap 101 XLM (must revert) ==="
invoke paystream-owner yes create_schedule --payee "$PAYEE" \
  --amount_per_period $((101 * XLM)) --period 60 --start_at "$(( $(date +%s) + 30 ))" \
  --total_budget $((101 * XLM))
echo "=== NEGATIVE: overcommit budget 451 XLM (must revert InsufficientVaultBalance) ==="
invoke paystream-owner yes create_schedule --payee "$PAYEE" \
  --amount_per_period $((10 * XLM)) --period 60 --start_at "$(( $(date +%s) + 30 ))" \
  --total_budget $((451 * XLM))
echo "=== waiting 65s for period 2 ==="
sleep 65
echo "=== keeper execute_due 0 (payment 2) ==="
invoke paystream-keeper yes execute_due --executor "$KEEPER" --schedule_id 0
echo "=== get_schedule 0 (read) ==="
invoke paystream-owner no get_schedule --schedule_id 0
echo "=== vault state (reads) ==="
invoke paystream-owner no vault_balance
invoke paystream-owner no total_committed
invoke paystream-owner no available_balance
invoke paystream-owner no daily_spent_today
echo "=== payee balance (Horizon) ==="
curl -s "https://horizon-testnet.stellar.org/accounts/$PAYEE" | python3 -c "import json,sys; d=json.load(sys.stdin); print([b['balance'] for b in d.get('balances',[]) if b['asset_type']=='native'])"
echo "=== PROOF DONE ==="
