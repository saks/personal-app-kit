/**
 * Launcher-side entry: the WDIO config factory and Node helpers. The in-webview helpers
 * (`@saks/kit-e2e/dom`, `/viewport`, `/clock`, `/sheet`) are separate entries because they import
 * `@wdio/globals`, which only has a browser inside a WDIO worker.
 */
export { binaryCandidates, findBinary } from "./binary.ts";
export {
  APP_START_TIMEOUT_MS,
  CONNECTION_RETRY_TIMEOUT_MS,
  MOCHA_TIMEOUT_MS,
  WAITFOR_TIMEOUT_MS,
  createConfig,
  parseHarness,
  tauriServicePath,
  type Harness,
  type HarnessOptions,
  type PrepareContext,
} from "./config.ts";
export { e2eLog } from "./log.ts";
export {
  clockDay,
  envVars,
  parseClock,
  parseClockDay,
  parseDbFileName,
  parseEnvPrefix,
  type Clock,
  type ClockDay,
  type DbFileName,
  type EnvPrefix,
  type EnvVars,
} from "./options.ts";
export {
  parseSeed,
  runSeedBin,
  type ParsedSeed,
  type SeedBinOptions,
  type SeedOptions,
} from "./seed.ts";
export {
  TURSO_DB_BIN_ENV,
  findTursodb,
  findTursodbIn,
  workspaceTursodb,
  type TursodbLookup,
} from "./tursodb.ts";
