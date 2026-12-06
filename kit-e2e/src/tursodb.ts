import fs from "node:fs";
import os from "node:os";
import path from "node:path";

/** Env var that points the harness (and kit-db host tests) at a specific local `tursodb`. */
export const TURSO_DB_BIN_ENV = "TURSO_DB_BIN";

/** Every input of the lookup, so the order is testable without touching the real env. */
export type TursodbLookup = {
  /** The app repo root; the pinned CLI lives at `<repoRoot>/.tursodb/tursodb`. */
  repoRoot: string;
  /** Value of `TURSO_DB_BIN`. Unset, empty or whitespace means "not set". */
  override: string | undefined;
  home: string | undefined;
  /** Value of `PATH`. */
  pathVar: string | undefined;
};

/** `<repoRoot>/.tursodb/tursodb`, where the apps' `scripts/fetch-tursodb.sh` installs the CLI. */
export function workspaceTursodb(repoRoot: string): string {
  return path.join(repoRoot, ".tursodb", "tursodb");
}

function isFile(candidate: string): boolean {
  try {
    return fs.statSync(candidate).isFile();
  } catch {
    return false;
  }
}

/**
 * `TURSO_DB_BIN`, then `<repoRoot>/.tursodb/tursodb`, then `~/.turso/tursodb`, then `PATH`:
 * the same order as `kit_db::paths::find_tursodb_bin_in`. A set `TURSO_DB_BIN` that is not a
 * file throws instead of falling through. `undefined` means every candidate missed.
 */
export function findTursodbIn(lookup: TursodbLookup): string | undefined {
  const override = lookup.override?.trim();
  if (override) {
    if (isFile(override)) {
      return override;
    }
    throw new Error(`${TURSO_DB_BIN_ENV}=${override} is not a file`);
  }
  const workspace = workspaceTursodb(lookup.repoRoot);
  if (isFile(workspace)) {
    return workspace;
  }
  if (lookup.home) {
    const home = path.join(lookup.home, ".turso", "tursodb");
    if (isFile(home)) {
      return home;
    }
  }
  return (lookup.pathVar ?? "")
    .split(path.delimiter)
    .filter((dir) => dir !== "")
    .map((dir) => path.join(dir, "tursodb"))
    .find(isFile);
}

/** {@link findTursodbIn} with the real env. Throws with the fetch hint when nothing is found. */
export function findTursodb(repoRoot: string): string {
  const found = findTursodbIn({
    repoRoot,
    override: process.env[TURSO_DB_BIN_ENV],
    home: os.homedir(),
    pathVar: process.env.PATH,
  });
  if (found === undefined) {
    throw new Error(
      `tursodb not found. Run ./scripts/fetch-tursodb.sh (installs ${workspaceTursodb(repoRoot)}), set ${TURSO_DB_BIN_ENV}, or put tursodb on PATH.`,
    );
  }
  return found;
}
