// Plain JS on purpose: `diagnoseEnvironment` is private in the service's typings, so a
// TypeScript subclass cannot override it. `allowJs` (without `checkJs`) builds this file.
import Worker, { launcher as TauriLauncher } from "@wdio/tauri-service";

export default Worker;

/**
 * `@wdio/tauri-service` probes cargo `tauri-driver` in `diagnoseEnvironment()` even for
 * `driverProvider: "embedded"`. That binary is the external Linux/Windows driver; the apps use
 * the in-app WebDriver server (`tauri-plugin-wdio-webdriver`) and must not need it.
 */
export class launcher extends TauriLauncher {
  async diagnoseEnvironment() {}
}
