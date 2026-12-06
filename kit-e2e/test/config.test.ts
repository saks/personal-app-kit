import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, it } from "node:test";
import {
  createConfig,
  MOCHA_TIMEOUT_MS,
  parseHarness,
  tauriServicePath,
  type HarnessOptions,
  type PrepareContext,
} from "../src/config.ts";
import { clockDay, envVars, parseClock, parseClockDay, parseDbFileName, parseEnvPrefix, type Clock } from "../src/options.ts";

let repoRoot: string;
let binary: string;
const saved = { ...process.env };

function options(overrides: Partial<HarnessOptions> = {}): HarnessOptions {
  return {
    repoRoot,
    binary: "Demo",
    specs: ["./tests/a.spec.ts", "./tests/b.spec.ts"],
    envPrefix: "DEMO_APP",
    dbFileName: "demo.db",
    clock: "2026-08-25",
    ...overrides,
  };
}

beforeEach(() => {
  repoRoot = fs.mkdtempSync(path.join(os.tmpdir(), "kit-e2e-config-"));
  binary = path.join(repoRoot, "src-tauri", "target", "debug", process.platform === "win32" ? "Demo.exe" : "Demo");
  fs.mkdirSync(path.dirname(binary), { recursive: true });
  fs.writeFileSync(binary, "");
});

afterEach(() => {
  fs.rmSync(repoRoot, { recursive: true, force: true });
  for (const key of Object.keys(process.env)) {
    if (!(key in saved)) {
      delete process.env[key];
    }
  }
});

describe("options parsing", () => {
  it("names the kit_db override variables from the prefix", () => {
    assert.deepEqual(envVars(parseEnvPrefix("MY_APP")), {
      dataDir: "MY_APP_DATA_DIR",
      dbPath: "MY_APP_DB_PATH",
      clock: "MY_APP_CLOCK",
    });
  });

  it("rejects prefixes kit_core::EnvPrefix rejects", () => {
    for (const raw of ["", "my_app", "1APP", "APP_", "A-B", "A".repeat(33)]) {
      assert.throws(() => parseEnvPrefix(raw), /env prefix/, raw);
    }
    assert.equal(parseEnvPrefix("A"), "A");
    assert.equal(parseEnvPrefix("A".repeat(32)), "A".repeat(32));
  });

  it("accepts only real YYYY-MM-DD days", () => {
    assert.equal(parseClockDay("2028-02-29"), "2028-02-29");
    for (const raw of ["2026-02-30", "2026-13-01", "2026-8-25", " 2026-08-25", "today"]) {
      assert.throws(() => parseClockDay(raw), /YYYY-MM-DD/, raw);
    }
  });

  it("parses one Clock for createConfig and clockDay", () => {
    const clock: Clock = { year: 2026, month: 11, day: 20, hour: 12 };
    assert.deepEqual(parseClock(clock), clock);
    assert.equal(clockDay(clock), "2026-11-20");
    assert.equal(parseHarness(options({ clock })).clock, "2026-11-20");
    assert.equal(parseHarness(options({ clock: "2026-11-20" })).clock, "2026-11-20");
    assert.deepEqual(parseClock("2026-11-20"), { year: 2026, month: 11, day: 20, hour: 0 });
  });

  it("rejects a non-real Clock day or an out-of-range hour", () => {
    for (const clock of [
      { year: 2026, month: 2, day: 30, hour: 12 },
      { year: 2026, month: 13, day: 1, hour: 0 },
    ]) {
      assert.throws(() => parseClock(clock), /YYYY-MM-DD/, JSON.stringify(clock));
    }
    for (const hour of [-1, 24, 12.5, NaN, Infinity]) {
      assert.throws(
        () => parseClock({ year: 2026, month: 11, day: 20, hour }),
        /hour|integer/,
        String(hour),
      );
    }
    assert.throws(() => parseClock({ year: 2026.5, month: 11, day: 20, hour: 12 }), /integer/);
  });

  it("wants a bare DB file name", () => {
    assert.equal(parseDbFileName("app.db"), "app.db");
    for (const raw of ["", ".", "..", "a/b.db", "a\\b.db"]) {
      assert.throws(() => parseDbFileName(raw), /bare file name/, raw);
    }
  });

  it("needs an absolute repo root, a spec and a built binary", () => {
    assert.throws(() => parseHarness(options({ repoRoot: "relative" })), /absolute/);
    assert.throws(() => parseHarness(options({ specs: [] })), /at least one spec/);
    assert.throws(() => parseHarness(options({ binary: "Missing" })), /Missing.* not found/);
  });

  it("finds target/debug before src-tauri/target/debug", () => {
    const top = path.join(repoRoot, "target", "debug", path.basename(binary));
    fs.mkdirSync(path.dirname(top), { recursive: true });
    fs.writeFileSync(top, "");
    assert.equal(parseHarness(options()).binaryPath, top);
  });
});

describe("createConfig", () => {
  it("drives the binary through the embedded service with no retries", () => {
    const config = createConfig(options());
    assert.deepEqual(config.specs, ["./tests/a.spec.ts", "./tests/b.spec.ts"]);
    assert.equal(config.maxInstances, 1);
    assert.equal(config.connectionRetryCount, 0);
    assert.equal(config.framework, "mocha");
    assert.deepEqual(config.mochaOpts, { ui: "bdd", timeout: MOCHA_TIMEOUT_MS });
    assert.deepEqual(config.capabilities, [
      { browserName: "tauri", browserVersion: "e2e", "tauri:options": { application: binary } },
    ]);
    const version = (config.capabilities as Array<{ browserVersion?: string }>)[0]?.browserVersion;
    assert.ok(typeof version === "string" && version.length > 0, "capability version/label must be non-empty");
    assert.deepEqual(config.services, [
      [tauriServicePath, { appBinaryPath: binary, driverProvider: "embedded", startTimeout: 120_000 }],
    ]);
    assert.ok(fs.existsSync(tauriServicePath), tauriServicePath);
    assert.ok((config.connectionRetryTimeout ?? 0) < MOCHA_TIMEOUT_MS);
  });

  it("onPrepare sets the prefixed env before the app hook runs", async () => {
    let seen: PrepareContext | undefined;
    let envAtHook: Record<string, string | undefined> = {};
    const config = createConfig(
      options({
        onPrepare(context) {
          seen = context;
          envAtHook = {
            dataDir: process.env.DEMO_APP_DATA_DIR,
            dbPath: process.env.DEMO_APP_DB_PATH,
            clock: process.env.DEMO_APP_CLOCK,
          };
        },
      }),
    );
    const onPrepare = config.onPrepare;
    assert.equal(typeof onPrepare, "function");
    await (onPrepare as () => Promise<void>)();
    assert.ok(seen);
    try {
      assert.ok(fs.statSync(seen.dataDir).isDirectory());
      assert.ok(path.basename(seen.dataDir).startsWith("demo_app-e2e-"));
      assert.equal(seen.dbPath, path.join(seen.dataDir, "demo.db"));
      assert.equal(seen.repoRoot, repoRoot);
      assert.deepEqual(envAtHook, { dataDir: seen.dataDir, dbPath: seen.dbPath, clock: "2026-08-25" });
    } finally {
      fs.rmSync(seen.dataDir, { recursive: true, force: true });
    }
  });

  it("onComplete runs the app teardown, then removes the temp dir on success", async () => {
    let seen: PrepareContext | undefined;
    let hookSawDir = false;
    const config = createConfig(
      options({
        onPrepare(context) {
          seen = context;
        },
        onComplete(context) {
          hookSawDir = fs.statSync(context.dataDir).isDirectory();
        },
      }),
    );
    await (config.onPrepare as () => Promise<void>)();
    assert.ok(seen);
    await (config.onComplete as (exitCode: number) => Promise<void>)(0);
    assert.equal(hookSawDir, true);
    assert.equal(fs.existsSync(seen.dataDir), false);
  });

  it("keeps the temp dir after a failed run so it can be inspected", async () => {
    let seen: PrepareContext | undefined;
    const config = createConfig(options({ onPrepare(context) { seen = context; } }));
    await (config.onPrepare as () => Promise<void>)();
    assert.ok(seen);
    try {
      await (config.onComplete as (exitCode: number) => Promise<void>)(1);
      assert.equal(fs.statSync(seen.dataDir).isDirectory(), true);
    } finally {
      fs.rmSync(seen.dataDir, { recursive: true, force: true });
    }
  });

  it("keeps the temp dir if the app onComplete hook throws", async () => {
    let seen: PrepareContext | undefined;
    const config = createConfig(
      options({
        onPrepare(context) {
          seen = context;
        },
        onComplete() {
          throw new Error("sidecar stop failed");
        },
      }),
    );
    await (config.onPrepare as () => Promise<void>)();
    assert.ok(seen);
    try {
      await assert.rejects(
        (config.onComplete as (exitCode: number) => Promise<void>)(0),
        /sidecar stop failed/,
      );
      assert.equal(fs.statSync(seen.dataDir).isDirectory(), true);
    } finally {
      fs.rmSync(seen.dataDir, { recursive: true, force: true });
    }
  });

  it("onComplete removes the original temp dir even if a hook rewrites context.dataDir", async () => {
    let seen: PrepareContext | undefined;
    const decoy = fs.mkdtempSync(path.join(os.tmpdir(), "kit-e2e-decoy-"));
    const config = createConfig(
      options({
        onPrepare(context) {
          seen = context;
          context.dataDir = decoy;
        },
        onComplete(context) {
          context.dataDir = decoy;
        },
      }),
    );
    await (config.onPrepare as () => Promise<void>)();
    assert.ok(seen);
    const original = path.dirname(seen.dbPath);
    try {
      await (config.onComplete as (exitCode: number) => Promise<void>)(0);
      assert.equal(fs.existsSync(original), false, "original temp dir should be removed");
      assert.equal(fs.statSync(decoy).isDirectory(), true, "decoy must be left alone");
    } finally {
      fs.rmSync(decoy, { recursive: true, force: true });
      fs.rmSync(original, { recursive: true, force: true });
    }
  });
});
