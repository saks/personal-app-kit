import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { installPinnedDate, restoreRealDate, type ClockScope } from "../src/clock.ts";
import { clockDay, parseClock, type Clock } from "../src/options.ts";

// Pure offset math of pinLocalClock, on a fake scope: the same function runs in the webview.
// Run under TZ=UTC and TZ=Pacific/Auckland (`npm run check`).
function scope(): ClockScope {
  return { Date };
}

function assertLocal(date: Date, y: number, m: number, d: number, h: number) {
  assert.deepEqual(
    [date.getFullYear(), date.getMonth() + 1, date.getDate(), date.getHours()],
    [y, m, d, h],
    `${date.toString()} (TZ=${process.env.TZ ?? "unset"})`,
  );
}

describe("installPinnedDate", () => {
  it("pins now to the local wall-clock hour", () => {
    const s = scope();
    installPinnedDate(s, 2026, 8, 25, 9);
    assertLocal(new s.Date(), 2026, 8, 25, 9);
    assert.ok(Math.abs(s.Date.now() - new Date(2026, 7, 25, 9).getTime()) < 5_000);
  });

  it("pins across local midnight and month ends", () => {
    for (const [y, m, d, h] of [
      [2026, 12, 31, 23],
      [2027, 1, 1, 0],
      [2028, 2, 29, 12],
      [2026, 4, 5, 1],
      [2026, 9, 27, 4],
    ] as const) {
      const s = scope();
      installPinnedDate(s, y, m, d, h);
      assertLocal(new s.Date(), y, m, d, h);
    }
  });

  it("leaves explicit dates alone", () => {
    const s = scope();
    installPinnedDate(s, 2026, 8, 25, 9);
    assert.equal(new s.Date(0).getTime(), 0);
    assert.equal(new s.Date("2020-01-02T03:04:05Z").toISOString(), "2020-01-02T03:04:05.000Z");
  });

  it("re-pins from the real clock and restores it", () => {
    const s = scope();
    installPinnedDate(s, 2026, 8, 25, 9);
    installPinnedDate(s, 2030, 1, 15, 18);
    assertLocal(new s.Date(), 2030, 1, 15, 18);
    restoreRealDate(s);
    assert.equal(s.Date, Date);
    assert.equal(s.__e2eRealDate, undefined);
    restoreRealDate(s);
    assert.equal(s.Date, Date);
  });

  it("is self-contained, so it can be serialized into the webview", () => {
    const s = scope();
    const fn = new Function(`return (${installPinnedDate.toString()});`)() as typeof installPinnedDate;
    fn(s, 2026, 8, 25, 9);
    assertLocal(new s.Date(), 2026, 8, 25, 9);
  });
});

describe("Clock", () => {
  it("feeds one object to installPinnedDate and clockDay", () => {
    const clock: Clock = parseClock({ year: 2026, month: 11, day: 20, hour: 12 });
    assert.equal(clockDay(clock), "2026-11-20");
    const s = scope();
    installPinnedDate(s, clock.year, clock.month, clock.day, clock.hour);
    assertLocal(new s.Date(), 2026, 11, 20, 12);
  });
});
