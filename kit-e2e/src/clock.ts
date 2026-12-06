/**
 * Pins the webview's local clock for UI code that reads `new Date()` (chrono `Local::now()` in
 * WASM). The host side is pinned separately by `<PREFIX>_CLOCK` (`createConfig`). Time keeps
 * running from the pinned instant; only the offset is fixed. Later spec files share the same
 * app, so call `unpinLocalClock` in `after`. Already-rendered components keep their values
 * until they re-render. After a new app process starts, pin again.
 */
import { browser } from "@wdio/globals";
import { parseClock, type Clock } from "./options.ts";

export type { Clock } from "./options.ts";

/** The part of `globalThis` the pin touches. */
export type ClockScope = { Date: DateConstructor; __e2eRealDate?: DateConstructor };

/**
 * Replaces `scope.Date` with one whose "now" is local `y-m-d h:00` in the scope's time zone,
 * still ticking. `month` is 1-12. Re-pinning starts from the real clock, not the pinned one.
 * Runs in the webview as-is (serialized), so it must not reference anything outside itself.
 */
export function installPinnedDate(
  scope: ClockScope,
  year: number,
  month: number,
  day: number,
  hour: number,
): void {
  const RealDate = scope.__e2eRealDate ?? scope.Date;
  const offset = new RealDate(year, month - 1, day, hour, 0, 0).getTime() - RealDate.now();
  class PinnedDate extends RealDate {
    constructor(...args: unknown[]) {
      if (args.length === 0) {
        super(RealDate.now() + offset);
      } else {
        super(...(args as [string]));
      }
    }
    static override now() {
      return RealDate.now() + offset;
    }
  }
  scope.__e2eRealDate = RealDate;
  scope.Date = PinnedDate as DateConstructor;
}

/** Undoes {@link installPinnedDate}. A no-op when nothing is pinned. */
export function restoreRealDate(scope: ClockScope): void {
  if (scope.__e2eRealDate) {
    scope.Date = scope.__e2eRealDate;
    delete scope.__e2eRealDate;
  }
}

/** `month` is 1-12; the instant is local time in the webview's zone. */
export async function pinLocalClock(clock: Clock): Promise<void>;
export async function pinLocalClock(year: number, month: number, day: number, hour: number): Promise<void>;
export async function pinLocalClock(
  yearOrClock: number | Clock,
  month?: number,
  day?: number,
  hour?: number,
): Promise<void> {
  const clock =
    typeof yearOrClock === "object" && yearOrClock !== null
      ? parseClock(yearOrClock)
      : parseClock({
          year: yearOrClock,
          month: month as number,
          day: day as number,
          hour: hour as number,
        });
  await browser.execute(
    `return (${installPinnedDate.toString()}).apply(null, [globalThis].concat(Array.from(arguments)));`,
    clock.year,
    clock.month,
    clock.day,
    clock.hour,
  );
}

export async function unpinLocalClock() {
  await browser.execute(`return (${restoreRealDate.toString()})(globalThis);`);
}
