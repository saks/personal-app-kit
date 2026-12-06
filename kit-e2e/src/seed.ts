import { execFileSync } from "node:child_process";
import { findBinary } from "./binary.ts";

const DEFAULT_TIMEOUT_MS = 60_000;

export type SeedBinOptions = {
  /** Absolute app repo root: `target/debug` and `src-tauri/target/debug` are looked up under it. */
  repoRoot: string;
  /** Cargo bin name, looked up with {@link findBinary}. */
  bin: string;
  /** Passed through to the bin; default `[]`. */
  args?: string[];
  /** Default `process.env` (already has the prefix vars when called from `createConfig`). */
  env?: NodeJS.ProcessEnv;
  /** Default 60_000; must be a positive finite number. */
  timeoutMs?: number;
};

/** Options on `createConfig({ seed })`. `repoRoot` and env come from the harness session. */
export type SeedOptions = {
  bin: string;
  args?: string[];
  timeoutMs?: number;
};

/** Parsed {@link SeedOptions}: timeout and args are filled in. */
export type ParsedSeed = {
  bin: string;
  args: string[];
  timeoutMs: number;
};

export function parseSeed(options: SeedOptions): ParsedSeed {
  if (typeof options.bin !== "string" || options.bin === "") {
    throw new Error(`seed.bin ${JSON.stringify(options.bin)} must be a non-empty Cargo bin name`);
  }
  const timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS;
  if (!Number.isFinite(timeoutMs) || timeoutMs <= 0) {
    throw new Error(`timeoutMs ${timeoutMs} must be a positive finite number`);
  }
  return { bin: options.bin, args: options.args ? [...options.args] : [], timeoutMs };
}

/**
 * Runs the app's seed bin (`execFileSync`, inherit stdio). Throws on a missing bin,
 * a non-zero exit, or a timeout. Does not invent a shell; the bin is the app's.
 */
export function runSeedBin(options: SeedBinOptions): void {
  const parsed = parseSeed(options);
  const binPath = findBinary(options.repoRoot, parsed.bin);
  execFileSync(binPath, parsed.args, {
    env: options.env ?? process.env,
    stdio: "inherit",
    timeout: parsed.timeoutMs,
  });
}
