import { browser } from "@wdio/globals";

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
  return query((testId) => {
    return document.querySelector(`[data-testid="${testId}"]`)?.textContent ?? "";
  }, id);
}

export async function waitForText(id: string, text: string) {
  await waitUntilTrue(
    async () => (await textOf(id)) === text,
    `${id} never became "${text}"`,
  );
}

export async function clickTestId(id: string) {
  await query((testId) => {
    const btn = document.querySelector(
      `[data-testid="${testId}"]`,
    ) as HTMLButtonElement | null;
    if (!btn) {
      throw new Error(`${testId} missing`);
    }
    btn.click();
  }, id);
}

export async function clickButtonByText(rootId: string | null, label: string) {
  await query(
    (root, text) => {
      const scope = root
        ? document.querySelector(`[data-testid="${root}"]`)
        : document;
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
    rootId,
    label,
  );
}

export async function setControl(
  id: string,
  value: string,
  event: "input" | "change",
) {
  await query(
    (testId, next, eventName) => {
      const node = document.querySelector(`[data-testid="${testId}"]`);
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
    id,
    value,
    event,
  );
}
