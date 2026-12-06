import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { byTestId, countTestId, testIdSelector } from "../src/dom.ts";

describe("testIdSelector", () => {
  it("builds a data-testid CSS selector", () => {
    assert.equal(testIdSelector("app-dock"), '[data-testid="app-dock"]');
    assert.equal(testIdSelector("today-title"), '[data-testid="today-title"]');
  });

  it("rejects an empty id or one that contains a double quote", () => {
    for (const id of ["", 'say "hi"', '"']) {
      assert.throws(() => testIdSelector(id), /test id/, JSON.stringify(id));
    }
  });
});

describe("dom exports", () => {
  it("exposes byTestId and countTestId", () => {
    assert.equal(typeof byTestId, "function");
    assert.equal(typeof countTestId, "function");
  });
});

