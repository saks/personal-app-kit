/**
 * `saks/kit-e2e/sheet: synthetic swipe-down on a kit-ui `Sheet` handle, for app e2e.
 *
 * WebKitGTK's WebDriver pointer actions don't reach the handle's Pointer Events
 * listeners, so the drag is dispatched as Pointer Events on `.kit-sheet-handle`
 * (the approach of Sickness Tracker's #226 swipe spec).
 */
import { query, testIdSelector } from "./dom.ts";

/** How fast the drag moves. */
export type SwipeSpeed =
  /** 40 ms between moves, like a deliberate drag: only the distance decides. */
  | "slow"
  /** 10 ms between moves: a downward fling (>= 0.5 px/ms) once the sheet moved >= 24 px. */
  | "fast";

export type SwipeSheetOptions = {
  /** How far down to drag, as a share of the panel height (0.6 = 60%). Must be > 0. */
  to: number;
  /** Default `"slow"`. */
  speed?: SwipeSpeed;
};

/** One `pointermove`: the offset below the press, and the pause before it. */
export type SwipeStep = { dy: number; waitMs: number };

const STEP_PX = 40;
const FIRST_STEP_PX = 10;
const SLOW_WAIT_MS = 40;
const FAST_WAIT_MS = 10;

/**
 * The moves of a drag to `to` of `panelHeight`, as downward offsets in px.
 * Slow: ST's steps (10, then every 40 px) below the end, then the end. Fast:
 * even steps of at most 40 px. The last offset is always the end.
 */
export function swipeSteps(panelHeight: number, options: SwipeSheetOptions): SwipeStep[] {
  const { to, speed = "slow" } = options;
  if (!Number.isFinite(to) || to <= 0) {
    throw new Error(`swipeSheet: "to" must be a positive share of the panel height, got ${to}`);
  }
  if (speed !== "slow" && speed !== "fast") {
    throw new Error(`swipeSheet: "speed" must be "slow" or "fast", got ${String(speed)}`);
  }
  const end = Math.round(panelHeight * to);
  const offsets: number[] = [];
  if (speed === "slow") {
    for (let dy = FIRST_STEP_PX; dy < end; dy += dy === FIRST_STEP_PX ? STEP_PX - FIRST_STEP_PX : STEP_PX) {
      offsets.push(dy);
    }
  } else {
    const count = Math.max(1, Math.ceil(end / STEP_PX));
    for (let i = 1; i < count; i++) {
      offsets.push(Math.round((end * i) / count));
    }
  }
  offsets.push(end);
  const waitMs = speed === "slow" ? SLOW_WAIT_MS : FAST_WAIT_MS;
  return offsets.map((dy) => ({ dy, waitMs }));
}

/**
 * Drags the handle of the sheet with `data-testid=testId` down to `to` of the
 * panel height and releases. It does not wait for the result: assert on the
 * sheet afterwards (closed, snapped back, or the app's discard question).
 * Throws if the sheet has no `.kit-sheet-handle` (swipe is off).
 */
export async function swipeSheet(testId: string, options: SwipeSheetOptions): Promise<void> {
  const selector = testIdSelector(testId);
  const box = await query(
    (sel: string) => {
      const handle = document.querySelector(`${sel} .kit-sheet-handle`);
      const panel = document.querySelector(`${sel} > .kit-sheet-panel`);
      if (!handle || !panel) {
        return null;
      }
      const h = handle.getBoundingClientRect();
      return {
        x: h.left + h.width / 2,
        y: h.top + h.height / 2,
        panel: panel.getBoundingClientRect().height,
      };
    },
    selector,
  );
  if (box === null) {
    throw new Error(`swipeSheet: ${testId} has no .kit-sheet-handle or .kit-sheet-panel`);
  }
  const steps = swipeSteps(box.panel, options);
  await query(
    async (sel: string, x: number, y: number, moves: SwipeStep[]) => {
      const handle = document.querySelector(`${sel} .kit-sheet-handle`);
      if (!handle) {
        throw new Error(`no handle in ${sel}`);
      }
      const fire = (type: string, dy: number, buttons: number) =>
        handle.dispatchEvent(
          new PointerEvent(type, {
            bubbles: true,
            cancelable: true,
            composed: true,
            pointerId: 7,
            pointerType: "mouse",
            isPrimary: true,
            button: 0,
            buttons,
            clientX: x,
            clientY: y + dy,
          }),
        );
      const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
      fire("pointerdown", 0, 1);
      for (const move of moves) {
        await pause(move.waitMs);
        fire("pointermove", move.dy, 1);
      }
      const last = moves[moves.length - 1];
      await pause(last ? last.waitMs : 0);
      fire("pointerup", last ? last.dy : 0, 0);
    },
    selector,
    box.x,
    box.y,
    steps,
  );
}
