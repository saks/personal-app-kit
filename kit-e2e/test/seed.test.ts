import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, it } from "node:test";
import { createConfig, parseHarness, type HarnessOptions, type PrepareContext } from "../src/config.ts";
import { parseSeed, runSeedBin } from "../src/seed.ts";

let repoRoot: string;
const exe = process.platform === "win32" ? ".exe" : "";
const saved = { ...process.env };

function debugBin(name: string): string {
  return path.join(repoRoot, "target", "debug", `${name}${exe}`);
}

function writeBin(name: string, script: string): string {
  const file = debugBin(name);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  // A POSIX shell stand-in; tests run on the Linux gate.
  fs.writeFileSync(file, script);
  fs.chmodSync(file, 0o755);
  return file;
}

function options(overrides: Partial<HarnessOptions> = {}): HarnessOptions {
  return {
    repoRoot,
    binary: "Demo",
    specs: ["./tests/a.spec.ts"],
    envPrefix: "DEMO_APP",
    dbFileName: "demo.db",
    clock: "2026-08-25",
    ...overrides,
  };
}

beforeEach(() => {
  repoRoot = fs.mkdtempSync(path.join(os.tmpdir(), "kit-e2e-seed-"));
  writeBin("Demo", "#!/bin/sh\nexit 0\n");
});

afterEach(() => {
  fs.rmSync(repoRoot, { recursive: true, force: true });
  for (const key of Object.keys(process.env)) {
    if (!(key in saved)) {
      delete process.env[key];
    }
  }
});

describe("parseSeed", () => {
  it("fills in default args and timeout, and rejects a bad timeout or empty bin", () => {
    assert.deepEqual(parseSeed({ bin: "e2e-prep" }), { bin: "e2e-prep", args: [], timeoutMs: 60_000 });
    assert.deepEqual(parseSeed({ bin: "e2e-prep", args: ["empty"], timeoutMs: 5_000 }), {
      bin: "e2e-prep",
      args: ["empty"],
      timeoutMs: 5_000,
    });
    assert.throws(() => parseSeed({ bin: "" }), /non-empty/);
    for (const timeoutMs of [0, -1, Number.NaN, Number.POSITIVE_INFINITY]) {
      assert.throws(() => parseSeed({ bin: "e2e-prep", timeoutMs }), /positive finite/, String(timeoutMs));
    }
  });
});

describe("runSeedBin", () => {
  it("runs a stand-in bin and passes args, env and the timeout", () => {
    const marker = path.join(repoRoot, "seeded.txt");
    writeBin(
      "e2e-prep",
      `#!/bin/sh
printf '%s\\n' "$1" "$SEED_MARK" > "$SEED_OUT"
exit 0
`,
    );
    runSeedBin({
      repoRoot,
      bin: "e2e-prep",
      args: ["hello"],
      env: { ...process.env, SEED_OUT: marker, SEED_MARK: "ok" },
    });
    assert.equal(fs.readFileSync(marker, "utf8"), "hello\nok\n");
  });

  it("throws when the bin is missing", () => {
    assert.throws(() => runSeedBin({ repoRoot, bin: "missing-prep" }), /missing-prep.* not found/s);
  });

  it("throws on a non-zero exit", () => {
    writeBin("e2e-prep", "#!/bin/sh\nexit 2\n");
    assert.throws(() => runSeedBin({ repoRoot, bin: "e2e-prep" }), /exit|status|Command failed/i);
  });

  it("throws when the bin exceeds timeoutMs", () => {
    writeBin("e2e-prep", "#!/bin/sh\nsleep 30\n");
    assert.throws(() => runSeedBin({ repoRoot, bin: "e2e-prep", timeoutMs: 200 }), /ETIMEDOUT|timed? ?out/i);
  });
});

describe("createConfig seed", () => {
  it("rejects a bad seed at parse time and runs the bin before onPrepare", async () => {
    assert.throws(() => parseHarness(options({ seed: { bin: "e2e-prep", timeoutMs: 0 } })), /positive finite/);
    const marker = path.join(repoRoot, "from-seed.txt");
    writeBin(
      "e2e-prep",
      `#!/bin/sh
printf '%s\\n' "$DEMO_APP_DATA_DIR" "$DEMO_APP_DB_PATH" "$DEMO_APP_CLOCK" > "${marker.replaceAll('"', '\\"')}"
exit 0
`,
    );
    let hookSaw = false;
    let seen: PrepareContext | undefined;
    const config = createConfig(
      options({
        seed: { bin: "e2e-prep" },
        onPrepare(context) {
          hookSaw = fs.existsSync(marker);
          seen = context;
        },
      }),
    );
    await (config.onPrepare as () => Promise<void>)();
    assert.ok(seen);
    try {
      assert.equal(hookSaw, true, "seed bin must run before onPrepare");
      const lines = fs.readFileSync(marker, "utf8").trim().split("\n");
      assert.deepEqual(lines, [seen.dataDir, seen.dbPath, "2026-08-25"]);
    } finally {
      await (config.onComplete as (exitCode: number) => Promise<void>)(0);
    }
  });
});
