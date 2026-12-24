// Replaces the Jack on this PC with the newest one that GitHub built, so nothing has to be
// built here: node scripts/update-my-jack.mjs
//
// The AI, the voices, your chats and your settings stay as they are. The old program is kept
// as "Jack (previous).exe", in case the new one has a problem.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, renameSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const REPO = "Chakradebest/jack";
const app = "versions/Jack app";
const run = (program, ...args) => execFileSync(program, args, { encoding: "utf8" }).trim();
if (!existsSync(join(app, "models/ai"))) throw new Error(`There is no Jack in "${app}". Run this in the Jack folder, or use the installer instead.`);

const builds = JSON.parse(run("gh", "api", `repos/${REPO}/actions/artifacts?name=Jack-windows-app&per_page=10`)).artifacts;
const newest = builds.find((b) => !b.expired && b.workflow_run.head_branch === "main");
if (!newest) throw new Error("GitHub has no finished build. Start one: gh workflow run Installers -f only=windows");
const commit = newest.workflow_run.head_sha.slice(0, 7);

const folder = mkdtempSync(join(tmpdir(), "jack-update-"));
try {
  run("gh", "run", "download", String(newest.workflow_run.id), "-R", REPO, "-n", "Jack-windows-app", "-D", folder);
  const fresh = join(folder, "jack.exe");
  if (!existsSync(fresh)) throw new Error("The download is incomplete. Try again.");
  // Only the Jack in this folder, never another program.
  run("powershell", "-NoProfile", "-Command", "Get-Process Jack -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq (Resolve-Path 'versions\\Jack app\\Jack.exe').Path } | Stop-Process; Start-Sleep 1");
  const old = join(app, "Jack (previous).exe");
  rmSync(old, { force: true });
  renameSync(join(app, "Jack.exe"), old);
  copyFileSync(fresh, join(app, "Jack.exe"));
} finally {
  rmSync(folder, { recursive: true, force: true });
}
console.log(`Jack is now the version GitHub built from ${commit}. Open it from the Start menu.`);
