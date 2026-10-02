#!/usr/bin/env node
/**
 * The release build on this machine — `npm run tauri -- build` — with the
 * product's bug-report key in it.
 *
 *   npm run release:build                          this OS's installers
 *   npm run release:build -- --bundles nsis        any `tauri build` arguments
 *
 * ⛔ **The release carries the report key** (owner, 2026-10-01;
 * `src-tauri/src/bugreport.rs`): `keys["capture"].k1` from
 * `~/.freally-bugs/keys.json` (made by Freally Bugs' `deploy.py`) goes into the
 * build's environment as `FREALLY_REPORT_KEY`, which `bugreport::build_key`
 * reads at compile time. It is never printed, and never written into the
 * repository or a log. Without the file the build is made without a key — and
 * offers no Report button and keeps no crash to report — and says so, loudly.
 *
 * ⚠ **Only here.** The gates (`npm run ci:local`, `.github/workflows/ci.yml`)
 * build without it, so every test build offers nothing, exactly as
 * `bugreport.rs` assumes; a stray `FREALLY_REPORT_KEY` in the shell never
 * decides what a release carries. `release.yml` runs on GitHub's machines,
 * which have no keys file: what it builds offers no report.
 *
 * This is Freally Flipcopy's `scripts/release-local.mjs` key handling (and
 * Freally MIDI Master's `release-build.mjs`): the same functions with this
 * product's key.
 */

import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { argv, env, execPath, exit, platform } from "node:process";
import { fileURLToPath } from "node:url";

const TOOL = "release-build";
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");

/** This product's slug in Freally Bugs' keys file. */
const PRODUCT = "capture";

/** Where Freally Bugs keeps the products' report keys. */
export const KEYS_FILE = join(env.USERPROFILE ?? homedir(), ".freally-bugs", "keys.json");

/**
 * This product's report key from `file`, as `FREALLY_REPORT_KEY` takes it
 * (`k1:<64 hex>`), or `null` and why not. ⛔ The why names the file and never
 * its contents: a JSON parse error quotes the text it choked on.
 */
export function reportKey(file = KEYS_FILE) {
  let keys;
  try {
    keys = JSON.parse(readFileSync(file, "utf8"));
  } catch {
    return { key: null, why: `${file} could not be read` };
  }
  const hex = keys?.keys?.[PRODUCT]?.k1;
  if (typeof hex !== "string" || !/^[0-9a-f]{64}$/i.test(hex))
    return { key: null, why: `${file} has no keys["${PRODUCT}"].k1 of 64 hex characters` };
  return { key: `k1:${hex}`, why: null };
}

/**
 * The environment the release build runs in: this one, with the report key —
 * or, without one, with none at all (a stray `FREALLY_REPORT_KEY` from the
 * shell never decides what a release carries).
 */
export function buildEnv(base, key) {
  const out = { ...base };
  delete out.FREALLY_REPORT_KEY;
  if (key) out.FREALLY_REPORT_KEY = key;
  return out;
}

/**
 * The `tauri build` the release runs, with `args` passed through: npm's own
 * CLI under this Node when `npm run` started us (`npm_execpath`), so no shell
 * is needed; otherwise `npm` itself, through the shell only on Windows (npm is
 * a `.cmd` there, which Node will not spawn without one).
 */
export function tauriBuild(args, npmExecPath = env.npm_execpath) {
  const tail = ["run", "tauri", "--", "build", ...args];
  if (npmExecPath) return { command: execPath, args: [npmExecPath, ...tail], shell: false };
  return { command: "npm", args: tail, shell: platform === "win32" };
}

function main() {
  const report = reportKey();
  if (report.key) {
    console.log(`${TOOL}: the report key (keys["${PRODUCT}"].k1) goes into this release build.`);
  } else {
    for (const line of [
      "",
      `⚠⚠⚠ NO REPORT KEY — ${report.why}.`,
      "⚠⚠⚠ This build is made WITHOUT one: it offers no Report button and keeps no crash to report.",
      "",
    ])
      console.warn(line && `${TOOL}: ${line}`);
  }
  const build = tauriBuild(argv.slice(2));
  const run = spawnSync(build.command, build.args, {
    cwd: ROOT,
    stdio: "inherit",
    env: buildEnv(env, report.key),
    shell: build.shell,
  });
  if (run.error) {
    console.error(`${TOOL}: could not run the Tauri build: ${run.error.message}`);
    exit(1);
  }
  exit(run.status ?? 1);
}

if (argv[1] && resolve(argv[1]) === fileURLToPath(import.meta.url)) main();
