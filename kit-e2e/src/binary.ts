import fs from "node:fs";
import path from "node:path";

const exe = process.platform === "win32" ? ".exe" : "";

/** Where a debug build of `name` may be: `target/debug`, then `src-tauri/target/debug`. */
export function binaryCandidates(repoRoot: string, name: string): string[] {
  const file = `${name}${exe}`;
  return [
    path.join(repoRoot, "target", "debug", file),
    path.join(repoRoot, "src-tauri", "target", "debug", file),
  ];
}

/** The first existing {@link binaryCandidates} entry; throws with every path it tried. */
export function findBinary(repoRoot: string, name: string): string {
  const candidates = binaryCandidates(repoRoot, name);
  const found = candidates.find((candidate) => fs.existsSync(candidate));
  if (found === undefined) {
    throw new Error(
      `${name}${exe} not found (build the debug binary with the e2e feature first). Looked in:\n${candidates.join("\n")}`,
    );
  }
  return found;
}
