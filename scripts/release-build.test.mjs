// `node --test scripts/*.test.mjs` (`npm run test:scripts`, a ci:local step).
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { execPath } from "node:process";
import { describe, it } from "node:test";
import { fileURLToPath } from "node:url";

import { buildEnv, reportKey, tauriBuild } from "./release-build.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");

// ⛔ Owner, 2026-10-01: a release carries the product's report key — read from
// Freally Bugs' keys file, into the build's environment only, never printed.
describe("the release's report key", () => {
  const HEX = "ab".repeat(32);

  /** `reportKey` of a keys file holding `text` (or none at all). */
  function keyOf(text) {
    const dir = mkdtempSync(join(tmpdir(), "capture-keys-"));
    try {
      const file = join(dir, "keys.json");
      if (text !== undefined) writeFileSync(file, text);
      return reportKey(file);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }

  it('is the file\'s keys["capture"].k1, as FREALLY_REPORT_KEY takes it', () => {
    const keys = { keys: { capture: { k1: HEX }, flipcopy: { k1: "cd".repeat(32) } } };
    assert.deepEqual(keyOf(JSON.stringify(keys)), { key: `k1:${HEX}`, why: null });
  });

  it("is never another product's key", () => {
    const keys = { keys: { flipcopy: { k1: HEX }, "midi-master": { k1: HEX } } };
    assert.equal(keyOf(JSON.stringify(keys)).key, null);
  });

  it("is none — and says why without quoting the file — when it is missing or damaged", () => {
    for (const text of [undefined, `{"keys": {"capture": {"k1": "${HEX}"`, '{"keys": {}}']) {
      const { key, why } = keyOf(text);
      assert.equal(key, null);
      assert.match(why, /keys\.json/);
      assert.ok(!why.includes(HEX), "the why never quotes the key");
    }
    assert.equal(keyOf(JSON.stringify({ keys: { capture: { k1: "not hex" } } })).key, null);
  });

  it("goes into the build, and a stray one from the shell never does", () => {
    const shell = { PATH: "/bin", FREALLY_REPORT_KEY: "k1:stray" };
    assert.deepEqual(buildEnv(shell, `k1:${HEX}`), {
      PATH: "/bin",
      FREALLY_REPORT_KEY: `k1:${HEX}`,
    });
    assert.deepEqual(buildEnv(shell, null), { PATH: "/bin" });
    assert.equal(shell.FREALLY_REPORT_KEY, "k1:stray", "the shell is left as it was");
  });

  // ⛔ The release build is the Tauri build, with the owner's arguments passed
  // through — and npm's own CLI under this Node when npm started us, so no
  // shell ever sees the environment that carries the key.
  it("runs the Tauri build, and through npm's CLI without a shell under `npm run`", () => {
    assert.deepEqual(tauriBuild(["--bundles", "nsis"], "/npm/bin/npm-cli.js"), {
      command: execPath,
      args: ["/npm/bin/npm-cli.js", "run", "tauri", "--", "build", "--bundles", "nsis"],
      shell: false,
    });
    const bare = tauriBuild([], "");
    assert.equal(bare.command, "npm");
    assert.deepEqual(bare.args, ["run", "tauri", "--", "build"]);
  });

  it("is what `npm run release:build` runs", () => {
    const scripts = JSON.parse(readFileSync(join(ROOT, "package.json"), "utf8")).scripts;
    assert.equal(scripts["release:build"], "node scripts/release-build.mjs");
    assert.match(scripts["test:scripts"], /node --test/);
  });
});
