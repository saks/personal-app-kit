import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { swipeSheet, swipeSteps } from "../src/sheet.ts";

const offsets = (steps: { dy: number }[]) => steps.map((step) => step.dy);

describe("swipeSteps", () => {
  it("slow: ST's steps (10, then every 40 px) below the end, then the end", () => {
    // ST #226: panel ~700 px, drag to 60%.
    const steps = swipeSteps(700, { to: 0.6 });
    assert.deepEqual(offsets(steps), [10, 40, 80, 120, 160, 200, 240, 280, 320, 360, 400, 420]);
    assert.ok(steps.every((step) => step.waitMs === 40));
  });

  it("slow: a short drag still ends exactly at the target", () => {
    assert.deepEqual(offsets(swipeSteps(400, { to: 0.05 })), [10, 20]);
    assert.deepEqual(offsets(swipeSteps(400, { to: 0.02 })), [8]);
  });

  it("fast: even steps of at most 40 px, 10 ms apart", () => {
    const steps = swipeSteps(500, { to: 0.2, speed: "fast" });
    assert.deepEqual(offsets(steps), [33, 67, 100]);
    assert.ok(steps.every((step) => step.waitMs === 10));
    // 100 px over the last moves is well above the 0.5 px/ms fling speed.
    const gaps = offsets(steps).map((dy, i, all) => dy - (all[i - 1] ?? 0));
    assert.ok(gaps.every((gap) => gap <= 40 && gap / 10 >= 0.5));
  });

  it("rejects a non-positive or non-finite share and an unknown speed", () => {
    for (const to of [0, -0.5, Number.NaN, Number.POSITIVE_INFINITY]) {
      assert.throws(() => swipeSteps(500, { to }), /"to"/, String(to));
    }
    assert.throws(
      () => swipeSteps(500, { to: 0.5, speed: "medium" as "slow" }),
      /"speed"/,
    );
  });
});

describe("sheet exports", () => {
  it("exposes swipeSheet", () => {
    assert.equal(typeof swipeSheet, "function");
  });
});
