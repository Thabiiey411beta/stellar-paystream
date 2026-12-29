/**
 * Attack lab — refusal proofs against the live testnet contract.
 *
 * Simulates hostile / invalid calls against the deployed Paystream
 * contract and prints the contract error each one reverts with.
 * Simulation only: nothing is signed or sent, no funds move, and no
 * secret is needed (source accounts are public addresses; Soroban
 * simulation records auth instead of enforcing signatures).
 *
 *   CONTRACT_ID=CB5H... npm run attack-lab
 *
 * Env: CONTRACT_ID (required); RPC_URL, NETWORK_PASSPHRASE optional.
 * Testnet only.
 */
import {
  Address,
  Contract,
  Networks,
  TransactionBuilder,
  nativeToScVal,
  rpc,
  xdr,
} from "@stellar/stellar-sdk";

const OWNER = "GC7LDLVU2Z5LWISC7EMSL3LWKNTOPIQGRBB7FTU2Z2KSIBLPXS6RYX2Y";
const KEEPER = "GDK7VDC2CWU4J2HKBA4DCFF2T3QRDJQKCHFC6BNWVH65DODLR3Q4DAQ4";
const PAYEE = "GD3OLEITQ3LUMK6LOIGM26XKLNW5E5RQCTQBHFKMHXILLH44VDWIFLW2";
const XLM = 10_000_000n;

// Contract error enum (contracts/paystream/src/lib.rs).
const ERRORS: Record<number, string> = {
  1: "ZeroAmount",
  2: "AmountExceedsPerPaymentCap",
  3: "BudgetExceedsCap",
  4: "BudgetBelowPayment",
  5: "PeriodOutOfRange",
  6: "StartInPast",
  7: "InsufficientVaultBalance",
  8: "ScheduleNotFound",
  9: "ScheduleNotActive",
  10: "PaymentNotDue",
  11: "DailyCapExceeded",
  12: "WithdrawExceedsAvailable",
  13: "ContractPaused",
  14: "Overflow",
};

interface Case {
  name: string;
  source: string;
  method: string;
  args: xdr.ScVal[];
  expect: number;
}

const addr = (a: string) => new Address(a).toScVal();
const i128 = (n: bigint) => nativeToScVal(n, { type: "i128" });
const u64 = (n: bigint) => nativeToScVal(n, { type: "u64" });

async function main(): Promise<void> {
  const contractId = process.env.CONTRACT_ID;
  if (!contractId) throw new Error("CONTRACT_ID env var is required");
  const server = new rpc.Server(
    process.env.RPC_URL ?? "https://soroban-testnet.stellar.org",
  );
  const passphrase = process.env.NETWORK_PASSPHRASE ?? Networks.TESTNET;
  const contract = new Contract(contractId);
  const now = BigInt(Math.floor(Date.now() / 1000));

  const cases: Case[] = [
    {
      name: "create schedule at 101 XLM/payment (cap 100)",
      source: OWNER,
      method: "create_schedule",
      args: [addr(PAYEE), i128(101n * XLM), u64(60n), u64(now + 60n), i128(101n * XLM)],
      expect: 2,
    },
    {
      name: "create schedule with 1,001 XLM budget (cap 1,000)",
      source: OWNER,
      method: "create_schedule",
      args: [addr(PAYEE), i128(10n * XLM), u64(60n), u64(now + 60n), i128(1001n * XLM)],
      expect: 3,
    },
    {
      name: "create schedule committing more than the vault holds",
      source: OWNER,
      method: "create_schedule",
      args: [addr(PAYEE), i128(100n * XLM), u64(60n), u64(now + 60n), i128(1000n * XLM)],
      expect: 7,
    },
    {
      name: "create schedule with 30s period (min 60s)",
      source: OWNER,
      method: "create_schedule",
      args: [addr(PAYEE), i128(10n * XLM), u64(30n), u64(now + 60n), i128(10n * XLM)],
      expect: 5,
    },
    {
      name: "create schedule starting in the past",
      source: OWNER,
      method: "create_schedule",
      args: [addr(PAYEE), i128(10n * XLM), u64(60n), u64(now - 3600n), i128(10n * XLM)],
      expect: 6,
    },
    {
      name: "execute completed schedule 0 again (double-pay)",
      source: KEEPER,
      method: "execute_due",
      args: [addr(KEEPER), u64(0n)],
      expect: 9,
    },
    {
      name: "execute nonexistent schedule 99",
      source: KEEPER,
      method: "execute_due",
      args: [addr(KEEPER), u64(99n)],
      expect: 8,
    },
    {
      name: "withdraw 10,000 XLM (more than uncommitted)",
      source: OWNER,
      method: "withdraw",
      args: [i128(10_000n * XLM)],
      expect: 12,
    },
    {
      name: "deposit zero",
      source: OWNER,
      method: "deposit",
      args: [i128(0n)],
      expect: 1,
    },
  ];

  let failures = 0;
  for (const c of cases) {
    const account = await server.getAccount(c.source);
    const tx = new TransactionBuilder(account, {
      fee: "100",
      networkPassphrase: passphrase,
    })
      .addOperation(contract.call(c.method, ...c.args))
      .setTimeout(30)
      .build();
    const sim = await server.simulateTransaction(tx);
    let got: number | null = null;
    let detail = "";
    if (rpc.Api.isSimulationError(sim)) {
      detail = sim.error;
      const m = detail.match(/Error\(Contract, #(\d+)\)/);
      if (m) got = Number(m[1]);
    }
    const ok = got === c.expect;
    if (!ok) failures += 1;
    console.log(
      JSON.stringify({
        case: c.name,
        method: c.method,
        expected: `#${c.expect} ${ERRORS[c.expect]}`,
        got: got === null ? detail.slice(0, 200) : `#${got} ${ERRORS[got] ?? "?"}`,
        refused: ok,
      }),
    );
  }
  console.log(
    JSON.stringify({ event: "attack_lab_done", cases: cases.length, failures }),
  );
  if (failures > 0) process.exit(1);
}

main().catch((err) => {
  console.error(err instanceof Error ? err.message : err);
  process.exit(1);
});
