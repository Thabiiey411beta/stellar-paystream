/**
 * Stellar Paystream keeper — the permissionless executor.
 *
 * Polls the Paystream contract for due schedules, simulates each
 * execution, and sends `execute_due` for the ones that will succeed.
 * The keeper holds no vault funds and needs no trust: the contract
 * enforces every cap on-chain, so a compromised or buggy keeper can
 * at worst pay a due payment early within the caps — it can never
 * overspend, redirect, or accelerate beyond one period per call.
 *
 * Testnet only. The keeper secret comes from the environment
 * (KEEPER_SECRET) and is never logged.
 */
import {
  Address,
  Contract,
  Keypair,
  Networks,
  TransactionBuilder,
  nativeToScVal,
  rpc,
  scValToNative,
  xdr,
} from "@stellar/stellar-sdk";

export interface KeeperConfig {
  rpcUrl: string;
  networkPassphrase: string;
  contractId: string;
  keeperSecret: string;
  pollMs: number;
  dryRun: boolean;
}

export function configFromEnv(): KeeperConfig {
  const contractId = process.env.CONTRACT_ID;
  const keeperSecret = process.env.KEEPER_SECRET;
  if (!contractId) throw new Error("CONTRACT_ID env var is required");
  if (!keeperSecret) throw new Error("KEEPER_SECRET env var is required");
  return {
    rpcUrl: process.env.RPC_URL ?? "https://soroban-testnet.stellar.org",
    networkPassphrase: process.env.NETWORK_PASSPHRASE ?? Networks.TESTNET,
    contractId,
    keeperSecret,
    pollMs: Number(process.env.POLL_MS ?? 15_000),
    dryRun: false,
  };
}

export interface Schedule {
  payee: string;
  amountPerPeriod: bigint;
  period: bigint;
  startAt: bigint;
  nextDueAt: bigint;
  totalBudget: bigint;
  paidTotal: bigint;
  paymentsMade: number;
  active: boolean;
}

export class PaystreamClient {
  readonly server: rpc.Server;
  readonly contract: Contract;
  readonly keeper: Keypair;

  constructor(private cfg: KeeperConfig) {
    this.server = new rpc.Server(cfg.rpcUrl, {
      // Allow http for a local RPC proxy / local network; the public
      // testnet RPC is https.
      allowHttp: cfg.rpcUrl.startsWith("http://"),
    });
    this.contract = new Contract(cfg.contractId);
    this.keeper = Keypair.fromSecret(cfg.keeperSecret);
  }

  get keeperAddress(): string {
    return this.keeper.publicKey();
  }

  /** Simulate a read-only contract call and return the native value. */
  async read<T>(method: string, ...args: xdr.ScVal[]): Promise<T> {
    const account = await this.server.getAccount(this.keeperAddress);
    const tx = new TransactionBuilder(account, {
      fee: "100",
      networkPassphrase: this.cfg.networkPassphrase,
    })
      .addOperation(this.contract.call(method, ...args))
      .setTimeout(30)
      .build();
    const sim = await this.server.simulateTransaction(tx);
    if (rpc.Api.isSimulationError(sim)) {
      throw new Error(`${method} simulation failed: ${sim.error}`);
    }
    if (!sim.result) throw new Error(`${method} simulation returned no result`);
    return scValToNative(sim.result.retval) as T;
  }

  async dueScheduleIds(max = 20): Promise<bigint[]> {
    return this.read<bigint[]>(
      "due_schedule_ids",
      nativeToScVal(max, { type: "u32" }),
    );
  }

  async getSchedule(id: bigint): Promise<Schedule> {
    const raw = await this.read<Record<string, unknown>>(
      "get_schedule",
      nativeToScVal(id, { type: "u64" }),
    );
    return {
      payee: String(raw.payee),
      amountPerPeriod: BigInt(raw.amount_per_period as bigint),
      period: BigInt(raw.period as bigint),
      startAt: BigInt(raw.start_at as bigint),
      nextDueAt: BigInt(raw.next_due_at as bigint),
      totalBudget: BigInt(raw.total_budget as bigint),
      paidTotal: BigInt(raw.paid_total as bigint),
      paymentsMade: Number(raw.payments_made),
      active: Boolean(raw.active),
    };
  }

  async scheduleCount(): Promise<bigint> {
    return this.read<bigint>("schedule_count");
  }

  async vaultState(): Promise<{
    owner: string;
    token: string;
    paused: boolean;
    vaultBalance: bigint;
    totalCommitted: bigint;
    availableBalance: bigint;
    dailySpentToday: bigint;
    caps: [bigint, bigint, bigint, bigint, bigint];
  }> {
    const [owner, token, paused, vaultBalance, totalCommitted, available, daily, caps] =
      await Promise.all([
        this.read<string>("owner"),
        this.read<string>("token"),
        this.read<boolean>("is_paused"),
        this.read<bigint>("vault_balance"),
        this.read<bigint>("total_committed"),
        this.read<bigint>("available_balance"),
        this.read<bigint>("daily_spent_today"),
        this.read<bigint[]>("caps"),
      ]);
    return {
      owner,
      token,
      paused,
      vaultBalance,
      totalCommitted,
      availableBalance: available,
      dailySpentToday: daily,
      caps: caps as [bigint, bigint, bigint, bigint, bigint],
    };
  }

  /**
   * Execute one due payment. Simulates first; a simulation error means
   * the contract would revert (not due, daily cap, paused, ...) and
   * nothing is sent. Returns the amount paid and the tx hash.
   */
  async executeDue(
    scheduleId: bigint,
  ): Promise<{ amount: bigint; hash: string } | { skipped: string }> {
    const account = await this.server.getAccount(this.keeperAddress);
    const tx = new TransactionBuilder(account, {
      fee: "1000000",
      networkPassphrase: this.cfg.networkPassphrase,
    })
      .addOperation(
        this.contract.call(
          "execute_due",
          new Address(this.keeperAddress).toScVal(),
          nativeToScVal(scheduleId, { type: "u64" }),
        ),
      )
      .setTimeout(60)
      .build();

    const sim = await this.server.simulateTransaction(tx);
    if (rpc.Api.isSimulationError(sim)) {
      return { skipped: sim.error };
    }
    if (this.cfg.dryRun) {
      const amount = sim.result
        ? (scValToNative(sim.result.retval) as bigint)
        : 0n;
      return { amount, hash: "dry-run" };
    }

    const prepared = rpc.assembleTransaction(tx, sim).build();
    prepared.sign(this.keeper);
    const sent = await this.server.sendTransaction(prepared);
    if (sent.status === "ERROR") {
      throw new Error(`send failed: ${JSON.stringify(sent.errorResult)}`);
    }
    // Poll for the result (testnet ledgers close ~every 5s).
    for (let i = 0; i < 30; i++) {
      const got = await this.server.getTransaction(sent.hash);
      if (got.status === rpc.Api.GetTransactionStatus.SUCCESS) {
        const amount = got.returnValue
          ? (scValToNative(got.returnValue) as bigint)
          : 0n;
        return { amount, hash: sent.hash };
      }
      if (got.status === rpc.Api.GetTransactionStatus.FAILED) {
        throw new Error(`transaction failed on-chain: ${sent.hash}`);
      }
      await sleep(2_000);
    }
    throw new Error(`transaction not confirmed in time: ${sent.hash}`);
  }

  /**
   * All contract events since a ledger. The RPC scans a bounded ledger
   * range (~10k ledgers) per getEvents call and returns empty pages
   * with an advancing cursor, so follow the cursor across the whole
   * window instead of stopping at the first short page.
   */
  async events(startLedger: number) {
    const latest = await this.latestLedger();
    const maxPages = Math.ceil((latest - startLedger) / 9_000) + 2;
    const all = [];
    let cursor: string | undefined;
    for (let page = 0; page < maxPages; page++) {
      const res = await this.server.getEvents({
        startLedger: cursor ? undefined : startLedger,
        filters: [{ type: "contract", contractIds: [this.cfg.contractId] }],
        cursor,
        limit: 100,
      } as Parameters<rpc.Server["getEvents"]>[0]);
      all.push(
        ...res.events.map((e) => ({
          ledger: e.ledger,
          txHash: e.txHash,
          topics: e.topic.map((t) => scValToNative(t)),
          value: scValToNative(e.value),
        })),
      );
      if (!res.cursor || res.cursor === cursor) break;
      cursor = res.cursor;
    }
    return all;
  }

  async latestLedger(): Promise<number> {
    const res = await this.server.getLatestLedger();
    return res.sequence;
  }
}

export function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export function log(entry: Record<string, unknown>): void {
  console.log(JSON.stringify({ ts: new Date().toISOString(), ...entry }));
}

/** One keeper pass: execute every currently-due schedule once. */
export async function keeperPass(client: PaystreamClient): Promise<number> {
  const due = await client.dueScheduleIds();
  let executed = 0;
  for (const id of due) {
    try {
      const result = await client.executeDue(id);
      if ("skipped" in result) {
        log({ event: "skipped", scheduleId: id.toString(), reason: result.skipped });
      } else {
        executed += 1;
        log({
          event: "executed",
          scheduleId: id.toString(),
          amountStroops: result.amount.toString(),
          txHash: result.hash,
        });
      }
    } catch (err) {
      log({
        event: "error",
        scheduleId: id.toString(),
        error: err instanceof Error ? err.message : String(err),
      });
    }
  }
  return executed;
}
