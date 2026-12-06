import { $, $$, browser } from "@wdio/globals";

/** `[data-testid="…"]`. Throws if `id` is empty or contains a double quote. */
export function testIdSelector(id: string): string {
  if (id === "" || id.includes('"')) {
    throw new Error(`test id ${JSON.stringify(id)} must be a non-empty string without a double quote`);
  }
  return `[data-testid="${id}"]`;
}

/** The WDIO element for `data-testid`, for `expect` / `waitForDisplayed`. */
export function byTestId(id: string): ReturnType<typeof $> {
  return $(testIdSelector(id));
}

/** How many elements currently match `data-testid`. */
export async function countTestId(id: string): Promise<number> {
  return (await $$(testIdSelector(id))).length;
}

export async function waitUntilTrue(
  fn: () => Promise<boolean>,
  timeoutMsg: string,
  timeout = 30000,
) {
  await browser.waitUntil(fn, { timeout, timeoutMsg, interval: 100 });
}

export async function query<T>(
  fn: (...args: any[]) => T,
  ...args: any[]
): Promise<T> {
  return (await browser.execute(fn as () => T, ...args)) as T;
}

export async function textOf(id: string) {
  return query((sel) => {
    return document.querySelector(sel)?.textContent ?? "";
  }, testIdSelector(id));
}

export async function waitForText(id: string, text: string) {
  await waitUntilTrue(
    async () => (await textOf(id)) === text,
    `${id} never became "${text}"`,
  );
}

export async function clickTestId(id: string) {
  await query(
    (sel, testId) => {
      const btn = document.querySelector(sel) as HTMLButtonElement | null;
      if (!btn) {
        throw new Error(`${testId} missing`);
      }
      btn.click();
    },
    testIdSelector(id),
    id,
  );
}

export async function clickButtonByText(rootId: string | null, label: string) {
  const rootSelector = rootId === null ? null : testIdSelector(rootId);
  await query(
    (root, text) => {
      const scope = root ? document.querySelector(root) : document;
      const button = [...(scope?.querySelectorAll("button") ?? [])].find((el) =>
        root
          ? el.textContent === text
          : (el.textContent ?? "").includes(text),
      );
      if (!button) {
        throw new Error(`${text} button missing`);
      }
      button.click();
    },
    rootSelector,
    label,
  );
}

export async function setControl(
  id: string,
  value: string,
  event: "input" | "change",
) {
  await query(
    (sel, testId, next, eventName) => {
      const node = document.querySelector(sel);
      if (
        !(node instanceof HTMLInputElement) &&
        !(node instanceof HTMLSelectElement) &&
        !(node instanceof HTMLTextAreaElement)
      ) {
        throw new Error(`no control ${testId}`);
      }
      node.value = next;
      node.dispatchEvent(new Event(eventName, { bubbles: true }));
    },
    testIdSelector(id),
    id,
    value,
    event,
  );
}
