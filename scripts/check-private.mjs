// Stops anything personal or secret from reaching GitHub, which is public.
// Git runs it by itself before every commit: see .githooks/pre-commit.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir, userInfo } from "node:os";

const OWNER = "chakradebest"; // the public GitHub name, which may appear
const git = (...args) => execFileSync("git", args, { encoding: "utf8", maxBuffer: 1e8 });
// On GitHub's computers the user has a made-up name, so only keys are looked for there.
const personal = process.env.CI ? [] : [userInfo().username, homedir(), homedir().replaceAll("\\", "/")].map((p) => p.toLowerCase());
const secret = /AIza[\w-]{30}|sk-[\w-]{20}|gh[pousr]_\w{30}|-----BEGIN [A-Z ]*PRIVATE KEY|[\w.+-]+@(gmail|outlook|hotmail|yahoo)\./;
const LARGEST = 5e6;

const files = git("ls-files", "-z").split("\0").filter(Boolean);
const wrong = [];
for (const file of files) {
  let bytes;
  try { bytes = readFileSync(file); } catch { continue; } // deleted, but not committed yet
  const text = bytes.toString("latin1");
  const plain = text.toLowerCase().replaceAll(OWNER, "");
  if (secret.test(text) || personal.some((p) => plain.includes(p))) wrong.push(`${file}: something private`);
  if (bytes.length > LARGEST) wrong.push(`${file}: ${Math.round(bytes.length / 1e6)} MB is too large for the code. AI models are downloaded, not stored here`);
}
const email = git("config", "user.email").trim();
if (!email.endsWith("@users.noreply.github.com") && !process.env.CI) wrong.push("Git would publish your real email address. Run: node scripts/set-up.mjs");
if (wrong.length) {
  console.error(`Not saved:\n  ${wrong.join("\n  ")}`);
  process.exit(1);
}
console.log(`${files.length} files checked, nothing private found`);
