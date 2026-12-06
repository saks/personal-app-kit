import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, it } from "node:test";
import { findTursodbIn, workspaceTursodb } from "../src/tursodb.ts";

let root: string;

function touch(file: string): string {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, "");
  return file;
}

beforeEach(() => {
  root = fs.mkdtempSync(path.join(os.tmpdir(), "kit-e2e-tursodb-"));
});

afterEach(() => {
  fs.rmSync(root, { recursive: true, force: true });
});

describe("findTursodbIn", () => {
  function layout() {
    const repoRoot = path.join(root, "repo");
    const home = path.join(root, "home");
    const binDir = path.join(root, "bin");
    return {
      repoRoot,
      home,
      binDir,
      override: path.join(root, "custom-tursodb"),
      workspace: workspaceTursodb(repoRoot),
      homeBin: path.join(home, ".turso", "tursodb"),
      pathBin: path.join(binDir, "tursodb"),
    };
  }

  it("puts the workspace CLI at <repo>/.tursodb/tursodb", () => {
    assert.equal(workspaceTursodb("/repo"), path.join("/repo", ".tursodb", "tursodb"));
  });

  it("checks TURSO_DB_BIN, workspace, ~/.turso, then PATH", () => {
    const l = layout();
    for (const file of [l.override, l.workspace, l.homeBin, l.pathBin]) {
      touch(file);
    }
    const lookup = {
      repoRoot: l.repoRoot,
      override: l.override,
      home: l.home,
      pathVar: ["", path.join(root, "nope"), l.binDir].join(path.delimiter),
    };
    assert.equal(findTursodbIn(lookup), l.override);
    assert.equal(findTursodbIn({ ...lookup, override: "  " }), l.workspace);
    fs.rmSync(l.workspace);
    assert.equal(findTursodbIn({ ...lookup, override: undefined }), l.homeBin);
    fs.rmSync(l.homeBin);
    assert.equal(findTursodbIn({ ...lookup, override: undefined }), l.pathBin);
    fs.rmSync(l.pathBin);
    assert.equal(findTursodbIn({ ...lookup, override: undefined }), undefined);
  });

  it("does not fall through when TURSO_DB_BIN is set but missing", () => {
    const l = layout();
    touch(l.workspace);
    assert.throws(
      () =>
        findTursodbIn({ repoRoot: l.repoRoot, override: l.override, home: l.home, pathVar: "" }),
      /TURSO_DB_BIN=.* is not a file/,
    );
  });

  it("skips a directory named tursodb", () => {
    const l = layout();
    fs.mkdirSync(l.workspace, { recursive: true });
    assert.equal(
      findTursodbIn({ repoRoot: l.repoRoot, override: undefined, home: undefined, pathVar: undefined }),
      undefined,
    );
  });
});
