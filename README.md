# personal-app-kit

Shared Rust crates for [octo-budget-rs](https://github.com/saks/octo-budget-rs) and [sickness_tracker](https://github.com/saks/sickness_tracker). Both apps are Rust, Tauri 2, Yew, Tailwind + daisyUI 5, Turso sync and Android. This kit holds the infrastructure they share (build helpers, identity config, sync types, theming, and later DB helpers and UI primitives) so a fix lands once instead of being copied. Domain code (records, budgets, doses, medications) stays in each app.

Plan and decisions: [sickness_tracker#87](https://github.com/saks/sickness_tracker/issues/87).

## Crates

| Crate | Target | What it is |
|---|---|---|
| `kit-core` | host + wasm | App identity newtypes, parsed once: `EnvPrefix`, `LogTag`, `StoragePrefix`; `log_tag!` checks a literal at compile time; `const_str::char_at` (`const` UTF-8 decode for literal checks) |
| `kit-build` | build-dependency | `emit_git_info(&EnvPrefix)`: sets `<PREFIX>_GIT_SHA` and `<PREFIX>_BUILT_AT` for `env!` |
| `kit-db` | host only (empty on wasm) | Turso helpers: shared `Conn` (clone the handle, not `turso::Connection`), sea-query `build`/`query`/`execute`, `with_transaction`, row readers, Mozilla CA bundle, `<PREFIX>_DATA_DIR`/`_DB_PATH`/`_CLOCK` overrides, `tursodb` lookup, `UtcMillis` (jiff `Timestamp`, stored RFC 3339 millis; `kit_db` re-exports `jiff`). No schema or DDL |
| `kit-theme` | host + wasm (`yew` feature) | Shared daisyUI theme set: `ThemePrefs`/`Theme` enums, `ThemeProvider` + `use_theme` (feature `yew`, persistence via `ThemeApi`, mirror keys from `StoragePrefix`), `AppearancePicker` (feature `yew`: theme cards with live swatch + mode join), `css/themes.css`, `css/appearance-picker.css`, `js/theme-boot.js` |
| `kit-sync-types` | host + wasm | Plain sync types both engines share: `SyncTrigger`, `FailureClass` + `FailureKind`, `SyncSkip`, `SyncBadge` + `badge(BadgeInput, BadgePolicy)`, `SyncUrl` / `AuthToken` (parsed once, token redacted). No engine, no built-in URLs |
| `kit-sync` | host only (empty on wasm) | Engine-agnostic sync scheduler on plain tokio (no Tauri, no turso): `AutoSync` single flight with a drop/panic-safe `Flight` guard and a follow-up cap, write timer, `Auto` debounce, backoff with `Jitter`, `NeedsUser` `Gate` and `Mode`, exit flush, `with_budget` → `BudgetExceeded`, `SyncPolicy` (defaults: today's timings). The app implements `Host` (pending, sync, emit, `FailureClass`, optional `wants_follow_up` and `suspended`) |
| `kit-ui` | host + wasm | Logic-only UI hooks, no markup except one named exception, the behaviour-only `sheet::Sheet` (bottom sheet / centred alert: structure, ARIA, keyboard lift, focus, inert background, scroll lock, dismissal with `DismissReason`, `SheetHandle` for the app's ✕ / Cancel, opt-in swipe-down on `Bottom { swipe: Swipe::Dismiss }` with a kit-rendered `.kit-sheet-handle`, optional unsaved-input guard `SheetProps::edits` (`Edits`, `PendingDismiss`); the look comes from the app; `css/sheet.css`): overlay stack (`use_overlay_host`, `use_overlay_keys`, `OverlayClose`, portals, topmost-only Escape and Tab wrap), Android Back as the topmost overlay's Escape (`claim_android_back`), IME inset `keyboard::bind` (fallback inset, reveal and first-tap-acts for `.kit-field` and text fields inside `.kit-sheet`), `pull_refresh` (`pull_offset`, `should_trigger`, `bind`), injected warn sink `set_warn` |
| `tauri-plugin-kit-android` | Android (host for tests; empty on wasm) | Shared WorkManager background-sync job: `SyncWorker` Kotlin library (linked into the app's Gradle build by `build.rs`), `background_sync!(fn() -> BackgroundSync)`, `lib_name!` (compile-time checked), `enqueue() -> Result<(), EnqueueError>`, `WorkerResult`, optional `init_logs`. JNI symbol fixed by the kit's package. Device test steps: `docs/android-background-sync-device-test.md` |

## npm package

| Package | Where | What it is |
|---|---|---|
| `@saks/kit-e2e` | `kit-e2e/` (root `package.json`) | Shared WebdriverIO harness for desktop e2e against a debug Tauri binary built with the in-app WebDriver plugin: `createConfig` (WDIO config factory: temp data dir, `<PREFIX>_DATA_DIR` / `_DB_PATH` / `_CLOCK`, optional `seed: { bin }`, timeouts, no connection retries, last-WebDriver-command diagnostics, optional app `onPrepare` / `onComplete`), the embedded `tauri-service` stub (no external `tauri-driver`), `findBinary`, `runSeedBin`, `findTursodb` (same order as `kit_db::paths`), one `Clock` type for the host env and `pinLocalClock`, and in-worker helpers `@saks/kit-e2e/dom` (`byTestId`, `countTestId`, `clickTestId`, …), `/viewport`, `/clock`, `/sheet` (`swipeSheet`). The WDIO stack is a package dependency. No page objects, fixtures or specs |

Every directory under `crates/` is a workspace member. Nothing app-specific is baked into a crate: URLs, env-var prefixes, log tags, storage keys and timings are typed config the app passes in. Exception: `kit-ui` keys on a DOM contract both apps share: `#kit-overlay-root` (`kit_ui::overlay::OVERLAY_ROOT_ID`), `[data-overlay-host]`, `.kit-keep-keyboard button`, `.kit-field`, `.kit-sheet` (`kit_ui::sheet::SHEET_CLASS`) and the `--ime-bottom` CSS variable. `css/sheet.css` also reads `--safe-top`, `--safe-bottom`, `--safe-left` and `--safe-right` (0 when unset). It reads all of them from the sheet's own subtree, so an app e2e can fake the keyboard by setting `--ime-bottom` (and `--safe-bottom`) on `.modal.kit-sheet`; the value on the element beats the one inherited from `<html>`. The whole scrim is the documented custom property `--kit-sheet-backdrop` (since v0.3.0 a CSS `background` value; v0.2.5 painted it over daisyUI's `.modal` scrim): the sheet's backdrop reads it as its `background`, and `.kit-sheet` itself is transparent. It fades in and out with the sheet. Default `oklch(0% 0 0 / 0.4)`, daisyUI's look. Set it on `:root` / `html` or on `.kit-sheet` (the kit never declares it). An app that set a colour over the old layering keeps the same look with two layers in one value: `.kit-sheet { --kit-sheet-backdrop: linear-gradient(color-mix(in oklab, var(--color-neutral) 60%, transparent) 0 0), oklch(0% 0 0 / 0.4); }`. A `Bottom` sheet with `swipe: Swipe::Dismiss` also renders `.kit-sheet-handle` (with `.kit-sheet-handle-pill`) as the panel's first child and wraps the header in `.kit-sheet-head`; sheets with swipe off keep the v0.2.5 DOM. Don't style `.kit-sheet > .modal-backdrop` or other kit internals directly.

## Using it from an app

Add the crates as **git dependencies pinned by tag**. Every kit crate shares one version and one tag, so use the same tag for all of them:

```toml
[build-dependencies]
kit-core = { git = "https://github.com/saks/personal-app-kit", tag = "v0.1.0" }
kit-build = { git = "https://github.com/saks/personal-app-kit", tag = "v0.1.0" }
```

The app's `Cargo.lock` records the exact commit, so builds are reproducible. Bump the tag in its own app PR, behind that app's normal gate.

While a kit PR is still open, an app PR may point at `branch = "<kit-branch>"` to try it, and must switch back to a tag before it merges. Never commit a `[patch]` section.

The repo is private, so cargo needs git credentials on every machine that builds the app, including the Android Gradle → cargo build (`net.git-fetch-with-cli = true` plus a token).

## Using the e2e harness from an app

npm cannot install a sub-directory of a git repo, so the kit root is the npm package. In the app's `e2e/package.json`, pin it by tag like the crates (the app's `package-lock.json` records the commit):

```json
"devDependencies": {
  "@saks/kit-e2e": "github:saks/personal-app-kit#v0.2.3"
}
```

The WDIO stack (`@wdio/cli`, `@wdio/local-runner`, `@wdio/mocha-framework`, `@wdio/spec-reporter`, `@wdio/globals`, `@wdio/native-types`, `@wdio/tauri-service`, `webdriverio`) is in the package's `dependencies` (and still in `peerDependencies`, so an app that lists them keeps working). The kit pins those packages to the exact versions `@wdio/tauri-service@1.5.1` requires (`@wdio/globals@9.31.3`, `webdriverio@9.31.9`, and the matching 9.31.x CLI / runner / mocha / reporter pins). An app that depends only on `@saks/kit-e2e` therefore gets a single `@wdio/globals@9.31.3` and a single `webdriverio@9.31.9`. Do not add direct `@wdio/*` or `webdriverio` dependencies with caret ranges: a `^` range can float past those pins and install a second copy. An app that depends only on `@saks/kit-e2e` for that stack can run `wdio` via the package `bin` (or a hoisted `@wdio/cli`). Keep `oxlint`, `typescript` and `@types/node` in the app: they lint the app's specs, not the harness. npm builds the package from the tag on install (`prepare` runs `tsc`); nothing is copied into the app.

- npm 12 refuses git dependencies by default. Add `allow-git=root` to `e2e/.npmrc`. On a tag bump, edit the ref and run `npm install --allow-git=all` once to rewrite the lockfile; `npm ci` then works with `allow-git=root`.
- The lockfile records the resolved URL as `git+ssh://git@github.com/saks/personal-app-kit.git#<sha>`. The repo is public, and npm 11/12 fetch that over HTTPS with no SSH key or token (see the spike on saks/personal-app-kit#36). A git `url."https://github.com/".insteadOf` rewrite (for both `ssh://git@github.com/` and `git@github.com:`) or a token is still needed if the repo is later made private, or if a tool honours the SSH URL in the lockfile instead of going through npm.
- `tsconfig.json`: `"module"` / `"moduleResolution": "NodeNext"` (the package uses `exports` subpaths), `"skipLibCheck": true` (WDIO's own typings need it), and `"types": ["node", "@wdio/globals/types", "@wdio/mocha-framework"]` for the specs.
- oxlint skips `node_modules/` through the app's `.gitignore`.
- npm `overrides` apply only in the **root** `package.json` of the install. A git dependency's `overrides` field is ignored, so the kit cannot ship an app's audit pins into that app. The kit also depends on those patched ranges best-effort (`serialize-javascript`, `mocha`, `diff`, `deepmerge-ts`, `@puppeteer/browsers`) so npm can dedupe them when nested ranges allow it. `expect-webdriverio@^6` now matches `@wdio/globals@9.31.3`'s peer (the v0.2.2 conflict with peer `^7` came from `@wdio/globals@9.33.1`). If `npm audit` in the app still reports the same findings, copy this block into the app's root `package.json` (re-check after a later WDIO bump; it may become unnecessary):

```json
"overrides": {
  "@puppeteer/browsers": "^3.2.1",
  "deepmerge-ts": "^8.0.2",
  "diff": "^8.0.3",
  "expect-webdriverio": "^6.0.9",
  "mocha": "^11.8.0",
  "serialize-javascript": "^7.1.4"
}
```

```ts
// e2e/wdio.conf.ts
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createConfig, type Clock } from "@saks/kit-e2e";

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

/** Shared by `createConfig` (`<PREFIX>_CLOCK`) and `pinLocalClock` in the specs. `month` is 1–12. */
const clock: Clock = { year: 2026, month: 8, day: 25, hour: 12 };

export const config = createConfig({
  repoRoot,
  binary: "MyApp", // target/debug/MyApp or src-tauri/target/debug/MyApp
  specs: ["./tests/home.spec.ts"],
  envPrefix: "MY_APP", // MY_APP_DATA_DIR, MY_APP_DB_PATH, MY_APP_CLOCK
  dbFileName: "app.db",
  clock,
  seed: { bin: "e2e-prep" }, // optional; runs after the env is set, before onPrepare
  // onPrepare remains for extra hooks (a sidecar, and so on).
});
```

Specs import the helpers from `@saks/kit-e2e/dom`, `@saks/kit-e2e/viewport`, `@saks/kit-e2e/clock` and `@saks/kit-e2e/sheet`. `/sheet` has `swipeSheet(testId, { to, speed })`: a synthetic swipe-down on a kit-ui `Sheet` handle (`.kit-sheet-handle`), dispatched as Pointer Events because WebKitGTK's WebDriver pointer actions don't reach the handle's listeners. `to` is how far down to drag, as a share of the panel height; `speed` is `"slow"` (default, 40 ms between moves, so only the distance decides) or `"fast"` (10 ms between moves, a downward fling). It returns after the release and does not wait for the sheet, so assert afterwards (closed, snapped back, or the app's discard question). It throws if the sheet has no handle (swipe off). The `/dom` helpers look up elements by `data-testid` (`byTestId`, `countTestId`, `clickTestId`, `textOf`, `waitForText`, `setControl`, and `clickButtonByText` when a root id is passed); the app's UI needs those attributes. After a successful run the kit removes the temp data dir once the app's `onComplete` has finished; a failed run leaves it in place and logs the path, so the DB can be inspected. A string `clock` and `pinLocalClock(year, month, day, hour)` still work.

## Releases

See [RELEASING.md](RELEASING.md). In short: one lockstep version for all crates, a tag `vX.Y.Z` only after `make check` passes and @saks merges, and **a breaking change always means a new tag**. A pushed tag is never moved or deleted.

## Develop

Rust stable (pinned in `rust-toolchain.toml`, with `wasm32-unknown-unknown`, rustfmt and clippy), `make`, `git` and `python3`.

```bash
make check   # tests-in-tests.rs and no-allow(dead_code) checks, fmt --check,
             # clippy -D warnings on host and wasm32-unknown-unknown, cargo test,
             # cargo doc -D warnings on host and wasm32-unknown-unknown
```

`make check` is the gate. GitHub Actions is off on purpose. It stays Node-free: the npm package is checked with its own command (Node 24+, npm 11+):

```bash
npm ci && npm run check   # oxlint --deny-warnings, tsc --noEmit, node --test --test-timeout=60000 under TZ=UTC and TZ=Pacific/Auckland
```

## Hard rules

- **No monkey-patching, vendoring or forking** of dependencies. If one seems unavoidable, raise it with @saks first and patch only when he explicitly asks.
- **Never touch prod data or the existing Turso / Turso Cloud databases.** Tests use local files and a local `tursodb` only.
- **No Turso access** of any kind (CLI, API, Cloud dashboard) without @saks's direct ask, and even then double-check before acting.
- No hardcoded database URLs, hosts or tokens. Never log or commit a token or sync key.
- No `unwrap`, `expect` or `panic!` outside tests, and no `allow(dead_code)`. The workspace lints and `make check` enforce both.
