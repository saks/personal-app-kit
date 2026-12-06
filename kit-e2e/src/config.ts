import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { WdioTauriConfig } from "@wdio/native-types";
import { findBinary } from "./binary.ts";
import { e2eLog } from "./log.ts";
import {
  clockDay,
  envVars,
  parseClock,
  parseDbFileName,
  parseEnvPrefix,
  type Clock,
  type ClockDay,
  type DbFileName,
  type EnvPrefix,
  type EnvVars,
} from "./options.ts";
import { parseSeed, runSeedBin, type ParsedSeed, type SeedOptions } from "./seed.ts";

/** The temp session the kit sets up in `onPrepare` and passes to the app hooks. */
export type PrepareContext = {
  repoRoot: string;
  dataDir: string;
  dbPath: string;
  env: EnvVars;
};

/** Raw options from the app's `wdio.conf.ts`. {@link createConfig} parses them once. */
export type HarnessOptions = {
  /** Absolute app repo root: `target/debug` and `.tursodb/` are looked up under it. */
  repoRoot: string;
  /** Debug binary name without extension (the Tauri product name). */
  binary: string;
  /** Spec files, relative to the app's `wdio.conf.ts`, in run order. */
  specs: string[];
  /** App env prefix, e.g. `MY_APP` → `MY_APP_DATA_DIR`, `MY_APP_DB_PATH`, `MY_APP_CLOCK`. */
  envPrefix: string;
  /** DB file name inside the temp data dir, e.g. `app.db`. */
  dbFileName: string;
  /** Pinned host clock for `<PREFIX>_CLOCK`. A `YYYY-MM-DD` string is that day at hour 0. */
  clock: Clock | string;
  /** Optional seed bin, run after the env is set and before the app's `onPrepare`. */
  seed?: SeedOptions;
  /** App seeding after the env is set and before the app starts (e.g. a sidecar). */
  onPrepare?: (context: PrepareContext) => void | Promise<void>;
  /** App teardown after the run (e.g. stopping a sidecar it started in `onPrepare`). The kit then removes the temp data dir on a successful run. */
  onComplete?: (context: PrepareContext) => void | Promise<void>;
};

/** {@link HarnessOptions} after parsing: every field is valid from here on. */
export type Harness = {
  repoRoot: string;
  binaryPath: string;
  specs: string[];
  prefix: EnvPrefix;
  dbFileName: DbFileName;
  clock: ClockDay;
  seed?: ParsedSeed;
  onPrepare?: HarnessOptions["onPrepare"];
  onComplete?: HarnessOptions["onComplete"];
};

/** Mocha's per-test timeout. A hung WebDriver command must fail before it. */
export const MOCHA_TIMEOUT_MS = 120_000;
export const WAITFOR_TIMEOUT_MS = 20_000;
export const CONNECTION_RETRY_TIMEOUT_MS = 30_000;
export const APP_START_TIMEOUT_MS = 120_000;

/** The embedded `tauri-service` stub next to this module (plain JS in `src/` and `dist/`). */
export const tauriServicePath = fileURLToPath(new URL("./tauri-service.js", import.meta.url));

export function parseHarness(options: HarnessOptions): Harness {
  if (!path.isAbsolute(options.repoRoot)) {
    throw new Error(`repoRoot ${JSON.stringify(options.repoRoot)} must be absolute`);
  }
  if (options.specs.length === 0) {
    throw new Error("specs must list at least one spec file");
  }
  return {
    repoRoot: options.repoRoot,
    binaryPath: findBinary(options.repoRoot, options.binary),
    specs: [...options.specs],
    prefix: parseEnvPrefix(options.envPrefix),
    dbFileName: parseDbFileName(options.dbFileName),
    clock: clockDay(parseClock(options.clock)),
    seed: options.seed ? parseSeed(options.seed) : undefined,
    onPrepare: options.onPrepare,
    onComplete: options.onComplete,
  };
}

type LastCommand = { name: string; args: string; startedAt: number; endedAt?: number };

function describeArgs(args: unknown[]): string {
  const text = JSON.stringify(args) ?? "";
  return text.length > 160 ? `${text.slice(0, 160)}…` : text;
}

/**
 * The WDIO config for a debug Tauri binary driven through the in-app WebDriver plugin
 * (`driverProvider: "embedded"`). `onPrepare` makes a temp data dir, sets
 * `<PREFIX>_DATA_DIR`, `<PREFIX>_DB_PATH` and `<PREFIX>_CLOCK` for the app process, then
 * runs the optional `seed` bin and the app's hook. After the app's `onComplete`, the temp
 * data dir is removed when the run exits 0. On a failed run (or if the app hook throws) it
 * is left in place, and the path is logged, so the DB can be inspected. A failed test also
 * logs the last WebDriver command and whether it returned, so a webview stall reads
 * differently from a slow test.
 */
export function createConfig(options: HarnessOptions): WdioTauriConfig {
  const harness = parseHarness(options);
  const env = envVars(harness.prefix);
  // Per worker: the last WebDriver command, for timeout diagnostics.
  let lastCommand: LastCommand | undefined;
  let session: PrepareContext | undefined;
  // Snapshot before any app hook, so a hook that mutates `session.dataDir` cannot retarget cleanup.
  let dataDirToClean: string | undefined;
  return {
    runner: "local",
    specs: harness.specs,
    maxInstances: 1,
    capabilities: [
      {
        browserName: "tauri",
        // Spec reporter uses this as the label; without it the line is "RUNNING in undefined".
        browserVersion: "e2e",
        "tauri:options": { application: harness.binaryPath },
      },
    ],
    logLevel: "error",
    waitforTimeout: WAITFOR_TIMEOUT_MS,
    // A hung execute must fail before mocha's timeout and must not retry: retrying an
    // execute can click twice. The driver is local, so connection retries are not needed.
    connectionRetryTimeout: CONNECTION_RETRY_TIMEOUT_MS,
    connectionRetryCount: 0,
    services: [
      [
        tauriServicePath,
        {
          appBinaryPath: harness.binaryPath,
          driverProvider: "embedded",
          startTimeout: APP_START_TIMEOUT_MS,
        },
      ],
    ],
    framework: "mocha",
    reporters: ["spec"],
    mochaOpts: { ui: "bdd", timeout: MOCHA_TIMEOUT_MS },
    async onPrepare() {
      const dataDir = fs.mkdtempSync(
        path.join(os.tmpdir(), `${harness.prefix.toLowerCase()}-e2e-`),
      );
      const dbPath = path.join(dataDir, harness.dbFileName);
      process.env[env.dataDir] = dataDir;
      process.env[env.dbPath] = dbPath;
      process.env[env.clock] = harness.clock;
      e2eLog(`temp dir ${dataDir}, ${env.clock}=${harness.clock}`);
      session = { repoRoot: harness.repoRoot, dataDir, dbPath, env };
      dataDirToClean = dataDir;
      if (harness.seed) {
        runSeedBin({
          repoRoot: harness.repoRoot,
          bin: harness.seed.bin,
          args: harness.seed.args,
          timeoutMs: harness.seed.timeoutMs,
        });
      }
      await harness.onPrepare?.(session);
    },
    beforeCommand(commandName: string, args: unknown[]) {
      lastCommand = { name: commandName, args: describeArgs(args), startedAt: Date.now() };
    },
    afterCommand(commandName: string) {
      if (lastCommand?.name === commandName && lastCommand.endedAt === undefined) {
        lastCommand.endedAt = Date.now();
      }
    },
    afterTest(
      test: { title: string },
      _context: unknown,
      result: { passed: boolean; duration: number },
    ) {
      if (result.passed || !lastCommand) {
        return;
      }
      const now = Date.now();
      const state =
        lastCommand.endedAt === undefined
          ? `still waiting after ${now - lastCommand.startedAt}ms`
          : `returned in ${lastCommand.endedAt - lastCommand.startedAt}ms, ${now - lastCommand.endedAt}ms ago`;
      e2eLog(
        `"${test.title}" failed after ${result.duration}ms; last WebDriver command ${lastCommand.name} ${lastCommand.args} (${state})`,
      );
    },
    async onComplete(exitCode: number) {
      const dataDir = dataDirToClean;
      let hookError: unknown;
      try {
        if (session) {
          await harness.onComplete?.(session);
        }
      } catch (err) {
        hookError = err;
      }
      if (dataDir !== undefined) {
        if (exitCode !== 0 || hookError) {
          e2eLog(`keeping temp dir ${dataDir} after a failed run, for debugging`);
        } else {
          fs.rmSync(dataDir, { recursive: true, force: true });
        }
      }
      if (hookError) {
        throw hookError;
      }
    },
  };
}
