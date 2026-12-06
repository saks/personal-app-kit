declare const brand: unique symbol;
type Brand<T, B extends string> = T & { readonly [brand]: B };

/** `MY_APP`: upper-case ASCII, digits and `_`, at most 32 chars (same rules as `kit_core::EnvPrefix`). */
export type EnvPrefix = Brand<string, "EnvPrefix">;
/** A local calendar day, `YYYY-MM-DD`, as `kit_db` parses `<PREFIX>_CLOCK`. */
export type ClockDay = Brand<string, "ClockDay">;
/** A bare file name (no directory part) for the app DB inside the temp data dir. */
export type DbFileName = Brand<string, "DbFileName">;

/** Local calendar clock. `month` is 1–12, `hour` is 0–23 (local noon is 12). */
export type Clock = { year: number; month: number; day: number; hour: number };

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

function isInt(value: unknown): value is number {
  return typeof value === "number" && Number.isInteger(value);
}

function formatClockDay(year: number, month: number, day: number): string {
  return `${String(year).padStart(4, "0")}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

function parseYyyyMmDd(raw: string): { year: number; month: number; day: number } {
  const match = CLOCK_DAY.exec(raw);
  if (match) {
    const [year, month, day] = [Number(match[1]), Number(match[2]), Number(match[3])];
    const date = new Date(Date.UTC(year, month - 1, day));
    if (
      date.getUTCFullYear() === year &&
      date.getUTCMonth() === month - 1 &&
      date.getUTCDate() === day
    ) {
      return { year, month, day };
    }
  }
  throw new Error(`clock ${JSON.stringify(raw)} must be a real YYYY-MM-DD day`);
}

export function parseClockDay(raw: string): ClockDay {
  parseYyyyMmDd(raw);
  return raw as ClockDay;
}

/**
 * Validates a {@link Clock}, or a `YYYY-MM-DD` string (hour defaults to 0).
 * Throws on a non-real Gregorian day or an hour outside 0–23.
 */
export function parseClock(input: string | Clock): Clock {
  if (typeof input === "string") {
    const day = parseYyyyMmDd(input);
    return { ...day, hour: 0 };
  }
  if (input === null || typeof input !== "object") {
    throw new Error(`clock ${JSON.stringify(input)} must be a Clock or a YYYY-MM-DD string`);
  }
  const { year, month, day, hour } = input;
  if (![year, month, day, hour].every(isInt)) {
    throw new Error(
      `clock ${JSON.stringify(input)} must have integer year, month (1-12), day and hour (0-23)`,
    );
  }
  if (hour < 0 || hour > 23) {
    throw new Error(`clock hour ${hour} must be 0-23`);
  }
  parseYyyyMmDd(formatClockDay(year, month, day));
  return { year, month, day, hour };
}

/** The `YYYY-MM-DD` day of a validated {@link Clock}, for `<PREFIX>_CLOCK`. */
export function clockDay(clock: Clock): ClockDay {
  const parsed = parseClock(clock);
  return formatClockDay(parsed.year, parsed.month, parsed.day) as ClockDay;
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
