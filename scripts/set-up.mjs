// Run once after cloning: node scripts/set-up.mjs
// Uses GitHub's no-reply address for commits in this folder, and checks each one for private things.
import { execFileSync } from "node:child_process";

const run = (program, ...args) => execFileSync(program, args, { encoding: "utf8" }).trim();
const [login, id] = run("gh", "api", "user", "-q", '.login+" "+(.id|tostring)').split(" ");
for (const [name, value] of [
  ["user.name", login],
  ["user.email", `${id}+${login}@users.noreply.github.com`],
  ["core.autocrlf", "false"],
  ["core.hooksPath", ".githooks"],
  ["credential.https://github.com.helper", "!gh auth git-credential"],
]) run("git", "config", name, value);
console.log(`Ready. Commits here are made as ${login}.`);
