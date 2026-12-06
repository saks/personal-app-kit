declare const brand: unique symbol;
type Brand<T, B extends string> = T & { readonly [brand]: B };

/** `MY_APP`: upper-case ASCII, digits and `_`, at most 32 chars (same rules as `kit_core::EnvPrefix`). */
export type EnvPrefix = Brand<string, "EnvPrefix">;
/** A local calendar day, `YYYY-MM-DD`, as `kit_db` parses `<PREFIX>_CLOCK`. */
export type ClockDay = Brand<string, "ClockDay">;
/** A bare file name (no directory part) for the app DB inside the temp data dir. */
export type DbFileName = Brand<string, "DbFileName">;

const ENV_PREFIX = /^[A-Z](?:[A-Z0-9_]{0,30}[A-Z0-9])?$/;
const CLOCK_DAY = /^(\d{4})-(\d{2})-(\d{2})$/;

export function parseEnvPrefix(raw: string): EnvPrefix {
  if (!ENV_PREFIX.test(raw)) {
    throw new Error(
      `env prefix ${JSON.stringify(raw)} must be A-Z, 0-9 and _, start with a letter, not end with _, at most 32 chars`,
    );
  }
  return raw as EnvPrefix;
}

export function parseClockDay(raw: string): ClockDay {
  const match = CLOCK_DAY.exec(raw);
  if (match) {
    const [year, month, day] = [Number(match[1]), Number(match[2]), Number(match[3])];
    const date = new Date(Date.UTC(year, month - 1, day));
    if (
      date.getUTCFullYear() === year &&
      date.getUTCMonth() === month - 1 &&
      date.getUTCDate() === day
    ) {
      return raw as ClockDay;
    }
  }
  throw new Error(`clock ${JSON.stringify(raw)} must be a real YYYY-MM-DD day`);
}

export function parseDbFileName(raw: string): DbFileName {
  if (raw === "" || raw === "." || raw === ".." || /[/\\]/.test(raw)) {
    throw new Error(`db file name ${JSON.stringify(raw)} must be a bare file name`);
  }
  return raw as DbFileName;
}

/** The three override variables `kit_db::paths::EnvOverrides` reads, named from the prefix. */
export type EnvVars = {
  dataDir: string;
  dbPath: string;
  clock: string;
};

export function envVars(prefix: EnvPrefix): EnvVars {
  return {
    dataDir: `${prefix}_DATA_DIR`,
    dbPath: `${prefix}_DB_PATH`,
    clock: `${prefix}_CLOCK`,
  };
}
