# Changelog

All kit crates share one version (see `RELEASING.md`). Newest first.

This file starts with the first release. Earlier work is in the git history and the merged PRs.

## v0.4.0

**Breaking** (saks/personal-app-kit#45). Replace chrono with jiff in kit-db. kit-build formats `built_at` from `SystemTime`.

- kit-db `UtcMillis` wraps `jiff::Timestamp` instead of `chrono::DateTime<Utc>`.

  - `as_datetime()` → `as_timestamp() -> Timestamp`
  - `From<DateTime<Utc>>` → `From<Timestamp>` (still truncates toward the past to milliseconds)
  - `local_date()`, `local_date_of()`, `parse_clock_override` and `EnvOverrides::clock_date()` return `jiff::civil::Date` instead of `chrono::NaiveDate`
  - Stored `Display` is unchanged: fixed-width `YYYY-MM-DDTHH:MM:SS.mmmZ`. jiff's `Timestamp` Display trims the fraction; the kit formats with `strftime("%Y-%m-%dT%H:%M:%S%.3fZ")`.
  - `FromStr` still accepts the previous RFC 3339 and offset-less forms (the parse corpus is frozen from chrono). Differences from chrono, all recorded in the corpus:

    - Also accepts: colon-less offsets (`+0000`, `+00`); RFC 9557 `[Zone]` / `[!Zone]` annotations; a comma fraction (`12:00:00,123Z`); offsets with seconds (`+00:00:30`); `+24:00`; a signed expanded year (`+002026-…`); `HH:MM` with an offset (`2026-10-18T12:00Z`); the basic format `20261018T120000Z`. `local_date_of` accepts the same extra RFC 3339 forms.
    - Rejects more than 9 fractional digits (`…00.1234567891Z`). Leap seconds store as 59 (`2016-12-31T23:59:60Z` → `…23:59:59.000Z`). `9999-12-31T23:59:59.999Z` is `InvalidTimestamp` (`Timestamp::MAX` is `9999-12-30T22:00:00.999999999Z`).
    - A UTC instant before year 0000 displays as `-001-…` (chrono wrote `-0001-…`). Outside the documented 0000–9999 text-order range.

  - `parse_clock_override` requires canonical `YYYY-MM-DD` (zero-padded, no sign). Chrono `%Y-%m-%d` also accepted `2026-8-25`, `2026-08-5`, `+2026-08-25` and `-001-01-01`.
  - `kit_db` re-exports `jiff` (`jiff = "1"`). The kit does not enable jiff's `js` feature; the app enables it for wasm.

- kit-build `built_at` uses `std::time::SystemTime`. The `YYYY-MM-DD HH:MM UTC` text is unchanged. No datetime crate.

Migration: bump every kit pin to `v0.4.0`. At `UtcMillis::from` / `as_timestamp` call sites use `jiff::Timestamp` (or `kit_db::jiff::Timestamp`). At `local_date` / `local_date_of` / `clock_date` use `jiff::civil::Date`. Parse stored timestamps as `UtcMillis` as before. Host `Cargo.lock` still contains chrono via `turso_core` / `turso_ext` until Turso moves; the kit no longer depends on chrono itself.

## v0.3.2

- turso pin `=0.8.3` → `=0.8.4`. kit-db `Error::retry` / `is_busy` re-checked against 0.8.4: `Busy`, `BusySnapshot`, and a `Busy` whose message contains `SQL statements in progress` classify the same way. sea-query `Value` variants kit-db names are unchanged.

  Migration: bump every kit pin to `v0.3.2` and the app's `turso` pin to `=0.8.4` in the same PR.

- `rust-version` `1.88` → `1.101` and `rust-toolchain.toml` `1.100` → `1.101`, matching both apps.
- `Cargo.lock`: dependency updates that come with that pin and toolchain.

## v0.3.1

Additive (saks/personal-app-kit#46, phase 3 part 1: unsaved-input guard). Detents are not part of this release.

- kit-ui `Sheet`: optional unsaved-input guard.

  - New prop `SheetProps::edits: Edits` (`#[prop_or_default]`, default `Edits::Clean`). `Edits::{Clean, Unsaved(Callback<PendingDismiss>)}`: the unsaved state carries the handler that shows the question, so "dirty" cannot be declared without saying what happens. Apps derive it from their typed draft compared with the saved value, not from a `bool` flag.
  - New `PendingDismiss`: proof that a guarded dismissal is waiting. Only the kit creates it; clones share one question and `PartialEq` compares by identity. `reason()`, `discard()` (runs the stopped dismissal unguarded: normal exit, then `on_dismiss` with the original reason) and `keep()` (the sheet stays as it was). One-shot: the first answer wins; later calls and calls after the sheet unmounts do nothing.
  - Guarded reasons: `Backdrop`, `Escape` (including Android Back), `Swipe`, `CloseButton`. `Programmatic` is never guarded, so Save / confirm paths close without asking; an app that wants a silent discard calls `request_dismiss(Programmatic)`.
  - One question at a time: a guarded request while a question is outstanding does nothing. Once the question is answered or every `PendingDismiss` clone is dropped, the next request asks again.
  - The keyboard rules come first and are unchanged: with the keyboard up, the first backdrop tap or Escape only blurs the field.
  - A guarded swipe settles the panel back to its open position, then the question shows: when the snap-back transition ends, or after its 250 ms fallback, whichever comes first, and only once. Under reduced motion the snap is instant and the question shows at once.
  - `SheetEscape::Custom` is unchanged; if its handler calls `request_dismiss(Escape)`, that goes through the guard.
  - The kit ships no question copy or markup. The app renders the question, for example as its own `Alert` sheet beside the guarded one, with `ReturnFocus::Previous`.

  Adoption: nothing changes for sheets that do not set `edits`. For a sheet with unsaved input, derive `Edits` from the draft, make sure Save / confirm close with `Programmatic` (or unmount at once), then `Swipe::Dismiss` can be turned on.

- `@saks/kit-e2e`: new in-worker entry `@saks/kit-e2e/sheet` with `swipeSheet(testId, { to, speed })` (additive). It drags the `.kit-sheet-handle` of the sheet with that `data-testid` down to `to` of the panel height and releases, dispatching Pointer Events on the handle (WebKitGTK's WebDriver pointer actions don't reach its listeners). `speed` is `"slow"` (default) or `"fast"` (a fling). The pure step list `swipeSteps` is unit-tested. Apps can replace their own synthetic handle drags with it.

- kit-ui `Sheet`: internal split only, no API change. `SheetProps`, `SheetVariant` and `Swipe` moved to `sheet/props.rs`; the pure dismissal decisions moved to `sheet/dismiss/rules.rs`. Public paths are unchanged.

## v0.3.0

**Breaking** (saks/personal-app-kit#46, phase 2). Turns `## Unreleased` (the #49 marker renames) plus swipe-down, the alert footer fix and the scrim move into one release.

- kit-ui: app-domain names removed from the kit's DOM contract and from kit comments, docs and examples (**Breaking (app markup)**; #49). No Rust API change: every renamed Rust item is private.

  - kit-ui `keyboard`: `.record-field` becomes `.kit-field`, and `.record-form button` becomes `.kit-keep-keyboard button`. Behaviour is unchanged.
  - kit-ui `overlay`: the kit-created overlay root `#form-overlay-root` becomes `#kit-overlay-root` (`OVERLAY_ROOT_ID` keeps its name).
  - Comments, docs and examples across the kit crates no longer use app names, app identity values or app issue references. App identities in examples and tests are neutral (`MY_APP`, `my-app`, `my_app_lib`, `APP`). Historical entries below are unchanged.

- kit-ui `Sheet`: opt-in swipe-down-to-close (**Breaking (API)**).

  - `SheetVariant::Bottom` is now a struct variant, `Bottom { swipe: Swipe }`; the default stays a bottom sheet with `Swipe::Off`. `Swipe::{Off, Dismiss}`, default `Off`. Swipe lives on the variant, so "Alert + swipe" cannot be expressed. It is opt-in until phase 3's unsaved-input guard exists.
  - With `Bottom { swipe: Swipe::Dismiss }` the kit renders `.kit-sheet-handle` (with `<span class="kit-sheet-handle-pill bg-base-content/30">`) as the panel's first child and wraps the app's header in `.kit-sheet-head`. There is no handle override prop. `Swipe::Off` and `Alert` render exactly the v0.2.5 DOM.
  - A downward drag on the handle, the header, or the body at `scrollTop == 0` moves the panel (transform only, `--kit-sheet-drag`). It dismisses at 30% of the panel height or on a fling (≥ 0.5 px/ms downward with ≥ 24 px), otherwise it snaps back (200 ms). A press under 8 px stays a tap; a horizontal-first move is dropped. Presses on text-entry controls and mouse drags on the body never drag. No drag while the keyboard is up; an in-progress drag snaps back. Input is ignored while exiting. Under reduced motion the panel follows the finger, and snap back and the exit are instant.
  - A swipe dismiss goes through the same path as `CloseButton`: `Dismisser::request(DismissReason::Swipe)`, the `kit-sheet-down` exit from the current drag offset, then `on_dismiss(DismissReason::Swipe)`.
  - `SheetHandle` / `use_sheet_handle` moved to their own module; the public path `kit_ui::sheet::` is unchanged.

- kit-ui `css/sheet.css`: the `.kit-sheet-foot` bottom padding is scoped to `.modal-bottom.kit-sheet .kit-sheet-foot`, so a centred `Alert` footer no longer gets the nav-bar / keyboard gap twice.

- kit-ui `css/sheet.css`: the kit now owns the whole scrim. `.kit-sheet` is transparent and `.kit-sheet > .modal-backdrop` paints `var(--kit-sheet-backdrop, oklch(0% 0 0 / 0.4))` as its `background`. The `kit-sheet-scrim-in` / `kit-sheet-scrim-out` animations are gone; the backdrop's existing opacity fades have the same timings. No visual change for an app that did not set the property.

  Migration (from v0.2.5):

  1. Markers (app markup):

     | Old (app markup) | New |
     |---|---|
     | class `record-field` | class `kit-field` |
     | class `record-form` on the container whose buttons keep the keyboard | add class `kit-keep-keyboard` (the app may keep `record-form` for its own CSS) |
     | `#form-overlay-root` (kit-created; only if the app references it) | `#kit-overlay-root` |

     Until an app switches its markup, fields outside sheets lose the fallback inset, the reveal and first-tap-acts, and buttons in a container marked only `record-form` no longer keep the keyboard up.

  2. API: `SheetVariant::Bottom` becomes `SheetVariant::Bottom { swipe: Swipe::Off }` (or `SheetVariant::default()`). To enable swipe: `variant={SheetVariant::Bottom { swipe: Swipe::Dismiss }}`. `on_dismiss` may now receive `DismissReason::Swipe`.

  3. Scrim: the kit now owns the whole scrim; the default equals the old daisyUI 40% black look. An app that set `--kit-sheet-backdrop` to a colour over the old layering uses the two-layer value to look the same:

     ```css
     --kit-sheet-backdrop: linear-gradient(color-mix(in oklab, var(--color-neutral) 60%, transparent) 0 0), oklch(0% 0 0 / 0.4);
     ```

  4. Alert footer: the doubled gap is gone. An app that compensated for it removes the compensation.

  sickness_tracker#222 and octo-budget-rs#207 switch in their v0.3.0 bump.

## v0.2.5

- kit-ui `Sheet` backdrop hook, **additive** (saks/personal-app-kit#46). No Rust API or markup change.

  - New documented CSS custom property `--kit-sheet-backdrop`: the sheet's `.modal-backdrop` uses it as its background colour, on top of daisyUI's `.modal` scrim, and its existing open/close opacity fade takes that colour from transparent and back (instant under `prefers-reduced-motion: reduce`). Default `transparent`, so an app that doesn't set it looks exactly as on v0.2.4. The kit never declares it, so it works when set on `:root` / `html` or on `.kit-sheet`.
  - The backdrop now covers the whole viewport (`position: fixed; inset: 0`), including the sheet's keyboard padding and the Alert's margins, so an app scrim has no gaps. Invisible while the property is unset.
  - Docs: the reference `scripts/kit-css.sh` in `docs/tailwind-across-crates.md` lists crates with POSIX `set -- kit-theme …` and passes `"$@"`, which fixes shellcheck SC2086 with more than one crate (no disable comment).

  Migration (from v0.2.4):

  1. Bump every kit pin to `v0.2.5` in lockstep.
  2. Optional: set the app's scrim, for example `.kit-sheet { --kit-sheet-backdrop: color-mix(in oklab, var(--color-neutral) 60%, transparent); }` in `input.css` (ST's pre-kit `bg-neutral/60`).
  3. Optional: in the app's own `scripts/kit-css.sh`, replace `KIT_CRATES="…"` / `$KIT_CRATES` with `set -- kit-theme kit-ui` / `"$@"` and drop any `# shellcheck disable=SC2086`.

## v0.2.4

- kit-ui: `sheet::Sheet`, one shared Yew bottom sheet / centred alert that owns the behaviour, not the look (saks/personal-app-kit#46, phase 1). Additive; no existing public API changes.

  - **Charter:** kit-ui's "no markup components" rule gets one named exception, `sheet::Sheet`. It renders structure, ARIA and behaviour classes only (`kit-sheet`, `kit-sheet-panel`, `kit-sheet-body`, `kit-sheet-foot`, `kit-sheet-alert`). Colours, radii, padding, width, the title and any ✕ come from the app (`panel_class`, `header`, `footer`, children). Any further markup component needs its own owner OK.
  - **API:** `Sheet` with `test_id`, `labelled_by`, `on_dismiss: Callback<DismissReason>` (the app unmounts; the sheet never removes itself), `variant: SheetVariant::{Bottom, Alert { described_by }}`, `height: SheetHeight::{Auto, Max(Percent), Fixed(Percent)}` (`Percent` is `1..=100`: `Percent::new::<85>()` for literals, checked at compile time, or `TryFrom<u8>` for runtime values; default cap 85dvh), `initial_focus: InitialFocus::{FirstFocusable, FirstIn, Exactly}`, `return_focus: ReturnFocus::{Previous, To}`, `escape: SheetEscape::{Dismiss, Custom}`, `handle: SheetHandle`, `panel_class`, `header`, `footer`. `DismissReason::{Backdrop, Escape, Swipe, CloseButton, Programmatic}` (`Swipe` is reserved for phase 2; nothing emits it yet). `SheetHandle` (from `use_sheet_handle()`, or `use_context::<SheetHandle>()` inside the sheet's header, body or footer) has `request_dismiss(reason)`, which goes through the same path as the backdrop and Escape: `CloseButton` for the app's ✕ / Cancel (animated, no blur-first while the keyboard is up), `Escape` from a `SheetEscape::Custom` handler that decides to close, and `Programmatic` after Save (at once). `SHEET_CLASS` = `"kit-sheet"`.
  - **Behaviour:** portalled into its own overlay host (Android Back arrives as Escape; topmost only); background `inert`, ref-counted per element so nested sheets can unmount in any order (an `inert` the app set itself is never touched), and `<html>` `overflow: hidden` while any sheet is mounted (scroll position kept); focus per `InitialFocus` on open with `preventScroll` (the panel itself when the target is missing or can't take focus), restored per `ReturnFocus` with `preventScroll` on close, but never out of an overlay still open above; Tab trapped. Backdrop (`Bottom` only) dismisses when `pointerdown` and `pointerup` both land on it within 8 px; the `Alert` backdrop is inert. While the keyboard is up (`--ime-bottom > 0`) a backdrop tap or an Escape only blurs the focused field. Backdrop, Escape and `CloseButton` play the exit animation, then emit `on_dismiss` (at once under `prefers-reduced-motion: reduce`). The app must unmount the sheet in `on_dismiss`; a sheet still mounted one tick later returns to open instead of staying frozen. `SheetEscape::Custom` hands the key to the app, which closes the sheet itself if it wants to.
  - **`css/sheet.css`** (unlayered, beats daisyUI's layered `.modal`): keyboard lift (`padding-bottom: var(--ime-bottom)`), panel cap `min(<height>, 100dvh - --ime-bottom - --safe-top - 1rem)`, scrolling body with `overscroll-behavior: contain`, nav-bar padding on `.kit-sheet-foot` (or a spacer after the body when there is no footer) of `max(--safe-bottom - --ime-bottom, min(1.25rem, --ime-bottom))`, `scroll-margin-block: 0.75rem` on fields, the Alert margins and cap, and the open/close motion (transform and opacity; daisyUI's modal transitions are off on the sheet). Every variable is read from the sheet's own subtree.
  - kit-ui `keyboard`: a text-entry control inside `.kit-sheet` now counts like `.record-field` for the 45% / 240 px fallback inset and the reveal on focus and re-measure. While such a field (or a `.record-field`) is focused, a tap on a button, `[role="button"]`, link, checkbox or radio inside `.kit-sheet` (or a label for one) keeps the keyboard up and clicks if the pointer moved under 8 px. `.record-field` / `.record-form button` behaviour is unchanged.
  - kit-ui `overlay`: the Tab trap also covers `a[href]`, `[tabindex]:not([tabindex="-1"])` and `[contenteditable]`, skips `[hidden]` / `[inert]` subtrees, and moves focus into the panel when Tab is pressed with focus outside it. New `overlay::first_focusable`.

  Migration (adoption issues; nothing changes for an app that only bumps the tag):

  1. Bump every kit pin to `v0.2.4` in lockstep.
  2. Add `kit-ui` to `KIT_CRATES` in `scripts/kit-css.sh` so `css/sheet.css` is inlined and kit-ui's sources join Tailwind's `@source`.
  3. Replace the app's sheet shell with a thin wrapper over `kit_ui::sheet::Sheet` that keeps the app look; drop `safe-pad-b` / `sheet-nav-inset` spacers and `max-h-[..dvh]` classes (use `SheetHeight` with `Percent::new::<N>()`). Wire the app's ✕ / Cancel to `SheetHandle::request_dismiss(DismissReason::CloseButton)` so it animates, and a `SheetEscape::Custom` close to `request_dismiss(DismissReason::Escape)`.
   - Chained sheets (one sheet opens the next and closes itself, for example ST actions → merge / move / person) pass `ReturnFocus::To(opener)` on the second sheet: its `Previous` is inside the first sheet, which is gone by close time.
  4. App e2e can fake the keyboard on a desktop (fine pointer) run by setting `--ime-bottom` (and `--safe-bottom`) on `.modal.kit-sheet`.

## v0.2.3

- `@saks/kit-e2e`: pin the WDIO stack to the exact versions `@wdio/tauri-service@1.5.1` requires, so an app that depends only on `@saks/kit-e2e` gets one `@wdio/globals@9.31.3` and one `webdriverio@9.31.9` (saks/personal-app-kit#42). No public kit-e2e API change; no Rust API change; `make check` stays Node-free.

  - Exact pins (no carets) in `dependencies` and `peerDependencies`: `@wdio/cli@9.31.9`, `@wdio/globals@9.31.3`, `@wdio/local-runner@9.31.9`, `@wdio/mocha-framework@9.31.9`, `@wdio/native-types@2.6.1`, `@wdio/spec-reporter@9.31.2`, `@wdio/tauri-service@1.5.1`, and `webdriverio@9.31.9` (now a direct dependency). A caret on `@wdio/globals` (`^9.31.3`) resolved to 9.33.1 and left a nested 9.31.3 under tauri-service; pinning only `@wdio/globals` still left a split `webdriverio` / `@wdio/cli`.
  - The suggested app `"@wdio/globals": "$@wdio/globals"` override is dropped: it only retargets when the app itself lists `@wdio/globals`. `expect-webdriverio@^6` now matches `@wdio/globals@9.31.3`'s peer (the v0.2.2 conflict with peer `^7` came from 9.33.1). Remaining audit overrides stay optional at the app root if `npm audit` still needs them.

  Migration (from v0.2.2):

  1. Bump the app pin to `v0.2.3`.
  2. Drop the `$` `@wdio/globals` override and any workaround direct `@wdio/globals` (or other WDIO) dependency added to force a single copy. Do not add direct `@wdio/*` or `webdriverio` deps with caret ranges.

## v0.2.2

- `@saks/kit-e2e` ergonomics from the first ST run (saks/personal-app-kit#39). No Rust API change; `make check` stays Node-free.

  - One `Clock` type (`{ year, month, day, hour }`) for `createConfig` and `pinLocalClock`. `parseClock` / `clockDay` validate a real Gregorian day and hour 0–23. A string `clock` (that day at hour 0) and the four-number `pinLocalClock` still work.
  - `@saks/kit-e2e/dom` exports `testIdSelector`, `byTestId` (the WDIO element) and `countTestId`, next to `clickTestId`.
  - `runSeedBin` and optional `createConfig({ seed: { bin } })`, run after the prefix env is set and before the app's `onPrepare`. `onPrepare` remains for extra hooks.
  - The WDIO stack (`@wdio/cli`, `@wdio/local-runner`, `@wdio/mocha-framework`, `@wdio/spec-reporter`, and the previous peers) is now in `dependencies` as well as `peerDependencies`, so an app can depend only on `@saks/kit-e2e`. A `wdio` bin forwards to the CLI. npm `overrides` still cannot travel from a git dependency; they belong in the app's root `package.json` if `npm audit` still needs them. Best-effort: the kit also depends on the patched ranges those overrides currently force, except `expect-webdriverio@^6` which conflicts with current `@wdio/globals` (peer `^7`).
  - Capabilities set `browserVersion: "e2e"` so the spec reporter prints `RUNNING in tauri e2e` instead of `RUNNING in undefined`.
  - `onComplete` removes a copy of the temp `dataDir` taken before any app hook, so a hook that mutates `context.dataDir` cannot retarget the cleanup.
  - Per-spec `reseed` is not shipped: restarting the embedded Tauri process mid-run would require patching `@wdio/tauri-service` or reimplementing its driver (report on #39). `runSeedBin` / `seed` cover the one-shot path.

  Migration (from v0.2.1):

  1. Prefer one `Clock` object shared by `createConfig({ clock })` and `pinLocalClock(clock)`.
  2. Import `byTestId` / `countTestId` from `@saks/kit-e2e/dom` and delete the app copies.
  3. Replace hand-rolled `execFileSync(findBinary(..., "e2e-prep"), ...)` with `seed: { bin: "e2e-prep" }`.
  4. WDIO packages may be dropped from the app's `devDependencies` (keep `oxlint`, `typescript`, `@types/node`). `overrides` still live only in the app if audit needs them.

## v0.2.1

- New npm package `@saks/kit-e2e` (root `package.json`, sources in `kit-e2e/`): the shared WebdriverIO harness, extracted from octo-budget-rs `e2e/` (saks/personal-app-kit#36). `createConfig({ repoRoot, binary, specs, envPrefix, dbFileName, clock, onPrepare?, onComplete? })` parses its options once (env prefix by `kit_core::EnvPrefix` rules, real `YYYY-MM-DD` clock, bare DB file name) and returns the WDIO config: embedded `tauri-service` stub (no `tauri-driver`), temp data dir with `<PREFIX>_DATA_DIR` / `_DB_PATH` / `_CLOCK` set before the app hook (removed after a successful `onComplete`; kept, and the path logged, after a failed run so the DB can be inspected), mocha 120 s / waitfor 20 s / connection 30 s with no retries, and last-WebDriver-command diagnostics on a failed test. Also `findBinary`, `findTursodb` (`TURSO_DB_BIN`, `<repo>/.tursodb/tursodb`, `~/.turso/tursodb`, `PATH`, as `kit_db::paths`) and the in-worker helpers `@saks/kit-e2e/dom`, `/viewport`, `/clock`. Not extracted: page objects, fixtures, `readCommentHits`, OB's sync sidecar, `form-overlay`, `overlay-scroll`. No Rust change; `make check` stays Node-free.

  Migration (optional; saks/sickness_tracker#182 adopts it first):

  1. `e2e/package.json`: `"@saks/kit-e2e": "github:saks/personal-app-kit#v0.2.1"` next to the app's WDIO devDependencies (`@wdio/globals`, `@wdio/native-types`, `@wdio/tauri-service` are peers).
  2. `e2e/.npmrc`: `allow-git=root` (npm 12 refuses git dependencies by default). A later tag bump: edit the ref, run `npm install --allow-git=all` once, commit the lockfile. The lockfile records `git+ssh://git@github.com/saks/personal-app-kit.git#<sha>`; npm 11/12 fetch the public repo over HTTPS with no SSH key. A `url."https://github.com/".insteadOf` rewrite (for `ssh://git@github.com/` and `git@github.com:`) or a token is needed if the repo is later private, or if a tool honours that SSH URL.
  3. `e2e/tsconfig.json`: `module` / `moduleResolution` `NodeNext`, `skipLibCheck: true`, `types: ["node", "@wdio/globals/types", "@wdio/mocha-framework"]`.
  4. Replace the generic parts of `wdio.conf.ts` with `createConfig`, keep the app's seeding in `onPrepare`, delete the app's copies of `tauri-service.js`, `findTursodb`, `dom` / `viewport` / `clock`, and import those from the package.

## v0.2.0

- **Breaking:** kit-db: the local `tursodb` convention moves from `<repo>/e2e/.tursodb/tursodb` to `<repo>/.tursodb/tursodb`. `workspace_tursodb_bin(manifest_dir)` returns `<manifest_dir>/../.tursodb/tursodb`; the old path is no longer looked at (no fallback). The lookup order is unchanged: `TURSO_DB_BIN`, then that path, then `~/.turso/tursodb`, then `PATH`. The CLI is used by host sync tests as well as e2e, so it no longer lives under `e2e/` (saks/personal-app-kit#35). Apps on `v0.1.1` keep working until they adopt this tag.

  Migration: in the same PR that bumps the kit tag to `v0.2.0`, each app:

  1. changes its `scripts/fetch-tursodb.sh` to install the pinned CLI at `<repo>/.tursodb/tursodb` (and to find it there);
  2. replaces `e2e/.tursodb/` with `.tursodb/` in its `.gitignore`;
  3. updates any doc, Makefile rule or e2e script that names `e2e/.tursodb`;
  4. re-runs the fetch script (or deletes the old `e2e/.tursodb/` and fetches again) so the binary is at the new path.

## v0.1.1

- kit-sync: no follow-up run after a failed sync, as in sickness_tracker. When an automatic run fails, the flight ends and the trigger queued behind it is dropped; the retry (or the next event) makes the next attempt. Before, the queued trigger ran right away, failed again offline, and the backoff counted the failure twice (first retry at 15 s instead of 5 s). Successful runs still drain the queue, including engine-requested follow-ups. No API change (saks/personal-app-kit#33).

  Migration: a background job that drives `Flight` itself (the loop in `Flight`'s docs) calls `Flight::next_queued` only after a successful `run`. After a failed `run` it drops the `Flight` instead (saks/sickness_tracker#98).

## v0.1.0

- tauri-plugin-kit-android: `kit-core` is a dependency only off wasm32, and `tracing` only on Android (plus host dev-dependencies), so Rust 1.100 reports no `unused_dependencies` warnings. No API change.

- kit-ui: new logic-only crate (host + wasm), extracted from octo-budget-rs `main` with the same API shape (saks/sickness_tracker#101). `overlay`: `OVERLAY_ROOT_ID`, `overlay_root`, `portal_overlay`, `OVERLAY_HOST_ATTR`, `use_overlay_host`, `portal_into`, `is_topmost`, `trap_tab`, `OverlayClose::{Click, Plain}`, `use_overlay_keys`. `back`: Android Back as the topmost overlay's Escape (`claim_android_back() -> BackGuard`, `dispatch_escape`), registered through `window.__TAURI__.app.onBackButtonPress` with no Kotlin or capability change. `keyboard`: `bind() -> Option<ImeGuard>`, `reveal_element`. `pull_refresh`: `RefreshCfg`, `THRESHOLD`, `REFRESHING_H`, `pull_offset`, `should_trigger`, `bind() -> PullGuard`. `ImeGuard` and `PullGuard` are `#[must_use]`, and dropping either removes its listeners. The app copies of `ImeGuard` left them registered; both apps already hold the guard until unmount. Warnings go through `kit_ui::set_warn(WarnFn)` (`WarnFn = fn(&str)`, default `console.warn`). No markup components and no CSS.

  Migration (saks/sickness_tracker#102, saks/octo-budget-rs#156): swap the app's `chrome` overlay items, `chrome::back`, `keyboard` and `pull_refresh` imports for `kit_ui::*`, and call `kit_ui::set_warn` at startup with the app's prefixed logger. The app keeps `.record-form` / `.record-field`, `--ime-bottom` and `.ptr-indicator` in its own markup and CSS.

- kit-db: a set `TURSO_DB_BIN` that is not an existing file is `Error::TursodbOverrideMissing` and does not fall through to the workspace binary, `~/.turso/tursodb`, or `PATH`. `find_tursodb_bin` and `find_tursodb_bin_in` return `Result<Option<PathBuf>>`. `Ok(None)` still means the override was unset and every fallback missed. `tursodb_bin_for_test` returns the override error as-is, and still returns `Error::TursodbNotFound` in that miss case. The not-found message names the workspace path, `~/.turso/tursodb`, and `PATH`.

  Migration: handle the `Result`. Apps that still use their own `#[cfg(test)]` copy are unchanged until they call the kit helper.

- kit-db: `with_transaction` and `in_transaction` pass a `Tx` into the closure. `Tx` runs statements on the open transaction and has no `connection()`. `BEGIN`, `COMMIT`, `END`, `ROLLBACK`, `SAVEPOINT`, and `RELEASE` on it return `Error::TransactionControl`. `begin` while a transaction is already open returns `Error::NestedTransaction`. A dangling rollback from a cancel is still applied before the next `BEGIN`.

  Migration:

  1. The closure takes `kit_db::query::Tx`, not `&Conn`.
  2. Sea-query and `Prepared` calls pass that `Tx` (`execute(tx, stmt)`, `prepared.execute(tx)`).
  3. Replace `tx.connection().execute` / `.query` inside the closure with `tx.execute_raw` / `tx.query_raw`. `query_raw` returns every row.
  4. `BEGIN`, `COMMIT`, `END`, `ROLLBACK`, `SAVEPOINT`, and `RELEASE` on `Tx` return `Error::TransactionControl`.
  5. `begin` or `with_transaction` while a transaction is already open returns `Error::NestedTransaction`.
- kit-db: `Error::retry()` returns `Option<Retry>`. `Retry::Statement` is a lock or sync apply/checkpoint (`turso::Error::Busy`, or text `database is busy`): retry that call. `Retry::Transaction` is `BusySnapshot`: roll back and retry the whole transaction. A `Busy` message containing `SQL statements in progress` is `None` (finish or reset the other statement; waiting does not help). `is_busy()` is `retry().is_some()`, so it stays true for both levels. The text fallback no longer matches `sync operation is in progress`.

  Inside `with_transaction` / `in_transaction`, match `retry()`. Retrying one statement when the level is `Transaction` fails again.

- tauri-plugin-kit-android: a background sync stops when the failure cannot clear itself. An unreadable data dir fails the job. A caught panic is retried once, then the job fails. A process that dies in the native call (release builds abort on panic) stops after five deaths, before the library is loaded again. An unknown result code is logged and fails the job. Offline and busy results still retry with WorkManager's backoff. The next save or pause still replaces the job and starts a fresh budget.

- tauri-plugin-kit-android: `Schedule`'s fields are private. Build one with `schedule!` (checked at compile time) or `Schedule::new`. Both delays are a whole number of milliseconds. Backoff must be from 10 s to 5 h, WorkManager's own limits. The initial delay must be at most `Schedule::MAX_INITIAL_DELAY`, which `setInitialDelay` accepts. The bridge sends milliseconds, so 10900 ms stays 10900 ms.

  Migration: replace `Schedule { initial_delay, backoff }` with `schedule!(initial_delay, backoff)`.
- tauri-plugin-kit-android: `enqueue` returns `Result<(), EnqueueError>`. `NoAndroidContext` means there is no application `Context` yet. `Jni` is the JNI or WorkManager failure as text, so the app does not depend on `jni`. `EnqueueError` is `#[non_exhaustive]`. A failure is still logged at `warn`. Success is `debug` (`sync: background job enqueued`).

  Migration: handle the `Result` at each call (`?` or `match`). A `match` needs a catch-all arm. The device-test warm path confirms the job with `dumpsys` or the WorkManager inspector. octo-budget-rs and sickness_tracker do this when they take the next tag.

- tauri-plugin-kit-android: `enqueue` in a cold WorkManager process uses the application `Context` `SyncWorker` passed to `runSync`, so a missing tao `ndk-context` is a logged error instead of a panic. The in-app call, after the Activity has started, is unchanged.

- kit-db: `query` and `Prepared::query` return `Vec<turso::Row>` after the statement has been stepped. Execution errors, including busy, come back from that call (`Error::is_busy`) and are logged with the SQL. Busy is logged at `debug`.

  Migration, when an app switches its reads to the kit:

  1. Replace `let mut rows = query(...).await?; while let Some(row) = rows.next().await?` with `let rows = query(...).await?; for row in rows`.
  2. Replace `rows.next().await?.is_some()` with `!rows.is_empty()`. Exists statements already use `LIMIT 1`.
  3. Match `Error::retry()`. `Retry::Statement` retries `query(...).await`. `Retry::Transaction` rolls back and retries the whole transaction. `is_busy()` is true for both.

- kit-db: `query`, `execute`, `Prepared::query`, `Prepared::execute`, `begin`, and `with_transaction` take `&Conn` instead of `&turso::Connection`. `in_transaction` takes `&Conn` and the transaction. `Conn` clones share one connection, so a cancelled or panicking transaction rolls back on the next statement of any clone instead of dropping that clone's write.

  Migration:

  1. Wrap `database.connect()` in `kit_db::query::Conn::new`.
  2. Pass `&Conn` to `query`, `execute`, `Prepared::query`, `Prepared::execute`, `begin`, `with_transaction`, and `in_transaction`.
  3. The closure receives `Tx`. Pass it to `query` / `execute`, or use `Tx::execute_raw` / `Tx::query_raw` for raw SQL.
  4. Share the handle with `Conn::clone`. Do not call `Connection::clone` on `connection()`.
  5. After a cancel or panic, the next statement on any clone rolls the open transaction back and then runs. Do not treat the connection as failed, and do not `COMMIT` to finish a cancelled transaction.

- kit-db: an engine-side rollback (for example `ON CONFLICT ROLLBACK`) no longer leaves the connection failing every later call. `in_transaction` still returns the closure's error.
- kit-sync: `on_suspended` ends the `Auto` debounce window while automatic runs are active, so the next resume syncs after a suspend even when the monotonic clock barely moved.
- kit-sync: `Host::suspended` receives the one pending count from `on_suspended`, then `Flush` runs unless the count is `Ok(0)`. Not called when automatic runs are inactive. octo-budget-rs moves `android_sync::enqueue()` into `Host::suspended`, enqueues when the count isn't `Ok(0)`, and drops its extra `pending()` call. (#18)
- kit-sync: `AutoSync::backoff_attempts` is the backoff counter (renamed from `failures`). It is not a UI failure streak. (#18)
- kit-sync-types: `SyncTrigger::from_host` is dropped. That routing is sickness_tracker-specific and wrong for apps that start `Auto`/`Online` from the host; keep the rule in the app. (#18)
- kit-sync: `Flight` is `#[must_use]`. `admit` starts the flight; `Admission::into_flight` takes the `Flight` out of the result. Dropping a `Flight` still ends the flight and drops a queued run. (#18)
- kit-db: `Error` is now `#[non_exhaustive]`. Apps matching it need a catch-all arm; new variants are no longer breaking. (#15)
- kit-db: `Error::UnsupportedValue` for sea-query value types kit-db does not bind (#7).
- kit-db: `write_mozilla_ca_file` writes a per-call temp file, `sync_all`s it and renames it over `cacert.pem`. (#15)
- kit-sync-types: `AuthToken` is wiped on drop (`zeroize`) (#14).
- tauri-plugin-kit-android: `BackgroundSync::init_logs`, an optional `fn()` the worker calls first in a cold process. Building `BackgroundSync` with a struct literal now needs `init_logs` (`None` keeps today's behaviour). (#15)
- tauri-plugin-kit-android: `SyncWorker` fails (no retry) when the native library cannot be loaded. (#15)
- kit-core: `const_str::char_at`, the `const` UTF-8 decoder shared with tauri-plugin-kit-android. (#15)
