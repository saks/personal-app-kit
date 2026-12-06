import { browser } from "@wdio/globals";
import { query, waitUntilTrue } from "./dom.ts";

export type Box = {
  top: number;
  right: number;
  bottom: number;
  left: number;
  width: number;
  height: number;
};

const SHORT_LANDSCAPE = "(orientation: landscape) and (max-height: 32rem)";

export function sameRow(a: Box, b: Box) {
  return Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 8;
}

export function leftOf(a: Box, b: Box) {
  return a.right <= b.left + 4;
}

export async function innerSize() {
  return query(() => ({
    width: window.innerWidth,
    height: window.innerHeight,
  }));
}

export async function rootRem() {
  return query(() => {
    return Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
  });
}

export async function matchesShortLandscape() {
  return query((media) => window.matchMedia(media).matches, SHORT_LANDSCAPE);
}

export type Size = {
  width: number;
  height: number;
};

// setWindowRect is the outer window. The driver subtracts chrome and applies the
// rest as the inner size, so the request is the CSS viewport plus chrome.
// Chrome is max(0, outer − viewport). Under Xvfb, tao's Linux outer size is the
// GDK frame extents and those are 0×0 with no window manager, while the CSS
// viewport is still the real window (800×600). Subtracting that viewport from 0
// produced height 411 − 600 = −189, which window/rect rejects (height is u32).
function outerEdge(desired: number, outer: number, view: number) {
  const chrome = outer - view;
  const sized = chrome >= 0 ? desired + chrome : desired;
  return Math.max(1, Math.round(sized));
}

async function setInner(width: number, height: number) {
  const outer = await browser.getWindowRect();
  const view = await innerSize();
  const nextWidth = outerEdge(width, outer.width, view.width);
  const nextHeight = outerEdge(height, outer.height, view.height);
  try {
    await browser.setWindowRect(outer.x, outer.y, nextWidth, nextHeight);
  } catch (error) {
    throw new Error(
      `setWindowRect ${nextWidth}×${nextHeight} failed (outer ${Math.round(outer.width)}×${Math.round(outer.height)}, viewport ${Math.round(view.width)}×${Math.round(view.height)})`,
      { cause: error },
    );
  }
}

async function waitForInner(width: number, height: number, timeoutMsg: string) {
  try {
    await waitUntilTrue(async () => {
      const next = await innerSize();
      return (
        Math.abs(next.width - width) <= 8 && Math.abs(next.height - height) <= 8
      );
    }, timeoutMsg, 10000);
  } catch (error) {
    const last = await innerSize();
    throw new Error(
      `webview stayed ${Math.round(last.width)}×${Math.round(last.height)}, wanted ${width}×${height}`,
      { cause: error },
    );
  }
}

export async function setCssSize(width: number, height: number) {
  await setInner(width, height);
  await waitForInner(width, height, `webview never became ${width}×${height}`);
}

function near(actual: number, wanted: number) {
  return Math.abs(actual - wanted) <= 8;
}

/**
 * Ask for a CSS viewport, then accept a shorter height if the OS clamps the
 * window to the work area (laptop visible frame, default Xvfb 1280×1024). Width
 * must still match, and the settled size must stay portrait (`height > width`).
 */
export async function setCssSizeAllowShorter(width: number, height: number) {
  await setInner(width, height);
  let previous: Size | undefined;
  try {
    await waitUntilTrue(
      async () => {
        const next = await innerSize();
        const widthOk = near(next.width, width);
        if (widthOk && near(next.height, height)) {
          return true;
        }
        const stable =
          previous !== undefined &&
          Math.abs(next.width - previous.width) <= 1 &&
          Math.abs(next.height - previous.height) <= 1;
        previous = next;
        return (
          widthOk &&
          stable &&
          next.height + 8 < height &&
          next.height > next.width
        );
      },
      `webview never became ${width}×${height} (or a shorter portrait clamp)`,
      10000,
    );
  } catch (error) {
    const last = await innerSize();
    throw new Error(
      `webview stayed ${Math.round(last.width)}×${Math.round(last.height)}, wanted ${width}×${height} (or a shorter portrait clamp)`,
      { cause: error },
    );
  }
}

export async function resizeInner(width: number, height: number) {
  await setCssSize(width, height);
  if (!(await matchesShortLandscape())) {
    const last = await innerSize();
    throw new Error(
      `short landscape media query did not match at ${Math.round(last.width)}×${Math.round(last.height)}`,
    );
  }
}

export async function restoreInner(size: Size) {
  await setInner(size.width, size.height);
  await waitForInner(size.width, size.height, "window never left short landscape");
  if (await matchesShortLandscape()) {
    const last = await innerSize();
    throw new Error(
      `short landscape media query still matched at ${Math.round(last.width)}×${Math.round(last.height)}`,
    );
  }
}

export async function box(selector: string): Promise<Box> {
  const found = await query((sel) => {
    const el = document.querySelector(sel) as HTMLElement | null;
    if (!el) {
      return null;
    }
    const rect = el.getBoundingClientRect();
    return {
      top: rect.top,
      right: rect.right,
      bottom: rect.bottom,
      left: rect.left,
      width: rect.width,
      height: rect.height,
    };
  }, selector);
  if (!found) {
    throw new Error(`${selector} missing`);
  }
  return found;
}

export async function buttonBox(rootSelector: string, label: string): Promise<Box> {
  const found = await query((root, text) => {
    const scope = document.querySelector(root);
    const button = [...(scope?.querySelectorAll("button") ?? [])].find((el) =>
      (el.textContent ?? "").includes(text),
    ) as HTMLElement | undefined;
    if (!button) {
      return null;
    }
    const rect = button.getBoundingClientRect();
    return {
      top: rect.top,
      right: rect.right,
      bottom: rect.bottom,
      left: rect.left,
      width: rect.width,
      height: rect.height,
    };
  }, rootSelector, label);
  if (!found) {
    throw new Error(`${label} button missing in ${rootSelector}`);
  }
  return found;
}

export async function css(selector: string, prop: string) {
  const value = await query((sel, name) => {
    const el = document.querySelector(sel);
    if (!el) {
      return null;
    }
    return getComputedStyle(el).getPropertyValue(name);
  }, selector, prop);
  if (value === null) {
    throw new Error(`${selector} missing`);
  }
  return value.trim();
}

export async function attr(selector: string, name: string) {
  const value = await query((sel, attrName) => {
    return document.querySelector(sel)?.getAttribute(attrName) ?? null;
  }, selector, name);
  if (value === null) {
    throw new Error(`${selector} missing ${name}`);
  }
  return value;
}
