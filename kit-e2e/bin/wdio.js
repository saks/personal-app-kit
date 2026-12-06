#!/usr/bin/env node
/**
 * Forwards to `@wdio/cli` so an app that depends only on `@saks/kit-e2e` can
 * run `wdio run wdio.conf.ts` without relying on a hoist into `e2e/node_modules/.bin`.
 *
 * `@wdio/cli` only exports `.`, so `require.resolve("@wdio/cli/bin/wdio.js")` fails;
 * resolve the package root from the public entry and join `bin/wdio.js`.
 */
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

function resolveWdioCli() {
  const resolved = fileURLToPath(import.meta.resolve("@wdio/cli"));
  let dir = path.dirname(resolved);
  while (true) {
    const pkg = path.join(dir, "package.json");
    if (fs.existsSync(pkg)) {
      return path.join(dir, "bin", "wdio.js");
    }
    const parent = path.dirname(dir);
    if (parent === dir) {
      break;
    }
    dir = parent;
  }
  throw new Error(`cannot find @wdio/cli package root from ${resolved}`);
}

const cli = resolveWdioCli();
if (!fs.existsSync(cli)) {
  throw new Error(`@wdio/cli bin not found at ${cli}`);
}
const child = spawn(process.execPath, [cli, ...process.argv.slice(2)], { stdio: "inherit" });
child.on("exit", (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
  } else {
    process.exit(code ?? 1);
  }
});
child.on("error", (err) => {
  console.error(err);
  process.exit(1);
});
