/**
 * Stellar Paystream agent entry point.
 *
 *   npm start              keeper loop + dashboard on PORT (default 8788)
 *   npm run once           one keeper pass, then exit
 *   npm run dry-run        one pass, simulate only, send nothing
 *   npm run history        print contract events as JSON lines
 *
 * Env: CONTRACT_ID, KEEPER_SECRET (required); RPC_URL,
 * NETWORK_PASSPHRASE, POLL_MS, PORT (optional). Testnet only.
 */
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  PaystreamClient,
  configFromEnv,
  keeperPass,
  log,
  sleep,
} from "./keeper.js";

const STROOPS_PER_XLM = 10_000_000n;

function xlm(stroops: bigint): string {
  const whole = stroops / STROOPS_PER_XLM;
  const frac = (stroops % STROOPS_PER_XLM).toString().padStart(7, "0");
  return `${whole}.${frac}`;
}

async function stateJson(client: PaystreamClient) {
  const [vault, count, ledger] = await Promise.all([
    client.vaultState(),
    client.scheduleCount(),
    client.latestLedger(),
  ]);
  const schedules = [];
  for (let i = 0n; i < count; i++) {
    const s = await client.getSchedule(i);
    schedules.push({
      id: i.toString(),
      payee: s.payee,
      amountPerPeriodXlm: xlm(s.amountPerPeriod),
      periodSeconds: s.period.toString(),
      nextDueAt: s.nextDueAt.toString(),
      totalBudgetXlm: xlm(s.totalBudget),
      paidTotalXlm: xlm(s.paidTotal),
      paymentsMade: s.paymentsMade,
      active: s.active,
    });
  }
  return {
    network: "Stellar testnet",
    contractId: process.env.CONTRACT_ID,
    keeper: client.keeperAddress,
    latestLedger: ledger,
    owner: vault.owner,
    token: vault.token,
    paused: vault.paused,
    vaultBalanceXlm: xlm(vault.vaultBalance),
    totalCommittedXlm: xlm(vault.totalCommitted),
    availableBalanceXlm: xlm(vault.availableBalance),
    dailySpentTodayXlm: xlm(vault.dailySpentToday),
    caps: {
      maxPerPaymentXlm: xlm(vault.caps[0]),
      maxPerDayXlm: xlm(vault.caps[1]),
      maxTotalBudgetXlm: xlm(vault.caps[2]),
      minPeriodSeconds: vault.caps[3].toString(),
      maxPeriodSeconds: vault.caps[4].toString(),
    },
    schedules,
  };
}

async function main(): Promise<void> {
  const args = process.argv.slice(2);
  const cfg = configFromEnv();
  cfg.dryRun = args.includes("--dry-run");
  const client = new PaystreamClient(cfg);

  if (args.includes("history")) {
    const latest = await client.latestLedger();
    // RPC retains roughly the last 7 days of events (~120k ledgers);
    // stay inside the window or the RPC returns an empty page.
    const start = Math.max(1, latest - 100_000);
    for (const e of await client.events(start)) {
      log({
        event: "contract_event",
        ledger: e.ledger,
        txHash: e.txHash,
        topics: e.topics.map(String),
        value: JSON.stringify(e.value, (_, v) =>
          typeof v === "bigint" ? v.toString() : v,
        ),
      });
    }
    return;
  }

  log({
    event: "keeper_start",
    contractId: cfg.contractId,
    keeper: client.keeperAddress,
    dryRun: cfg.dryRun,
  });

  if (args.includes("--once")) {
    const executed = await keeperPass(client);
    log({ event: "keeper_pass_done", executed });
    return;
  }

  const port = Number(process.env.PORT ?? 8788);
  const webDir = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "web");
  const server = createServer(async (req, res) => {
    try {
      if (req.url === "/api/state") {
        const body = JSON.stringify(await stateJson(client), null, 2);
        res.writeHead(200, { "content-type": "application/json" });
        res.end(body);
      } else {
        const html = await readFile(join(webDir, "index.html"), "utf8");
        res.writeHead(200, { "content-type": "text/html; charset=utf-8" });
        res.end(html);
      }
    } catch (err) {
      res.writeHead(500, { "content-type": "application/json" });
      res.end(
        JSON.stringify({
          error: err instanceof Error ? err.message : String(err),
        }),
      );
    }
  });
  server.listen(port, () =>
    log({ event: "dashboard_listening", url: `http://localhost:${port}` }),
  );

  for (;;) {
    try {
      await keeperPass(client);
    } catch (err) {
      log({
        event: "keeper_pass_error",
        error: err instanceof Error ? err.message : String(err),
      });
    }
    await sleep(cfg.pollMs);
  }
}

main().catch((err) => {
  console.error(err instanceof Error ? err.message : err);
  process.exit(1);
});
