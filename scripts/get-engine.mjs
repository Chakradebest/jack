// Downloads the program that runs Jack's AI on this computer (llama.cpp, 18 to 31 MB), into models/engine.
// Run with: node scripts/get-engine.mjs
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";

// One exact version, the one Jack was tested with.
const VERSION = "b13655";
const FILE = {
  "win32 x64": "win-vulkan-x64.zip",
  "win32 arm64": "win-vulkan-arm64.zip",
  "darwin arm64": "macos-arm64.tar.gz",
  "linux x64": "ubuntu-vulkan-x64.tar.gz",
  "linux arm64": "ubuntu-vulkan-arm64.tar.gz",
}[`${process.platform} ${process.arch}`];
if (!FILE) throw new Error("There is no ready-made engine for this computer.");

const folder = "models/engine";
if (existsSync(`${folder}/${VERSION}`)) {
  console.log("Already here.");
  process.exit();
}
// GitHub's own computers share one address, so there it helps to say who is asking.
const headers = { "User-Agent": "jack-setup", ...(process.env.GITHUB_TOKEN && { Authorization: `Bearer ${process.env.GITHUB_TOKEN}` }) };
const release = await fetch(`https://api.github.com/repos/ggml-org/llama.cpp/releases/tags/${VERSION}`, { headers });
if (!release.ok) throw new Error(`GitHub answered ${release.status}. Try again later.`);
const name = `llama-${VERSION}-bin-${FILE}`;
const file = (await release.json()).assets.find((a) => a.name === name);
if (!file?.digest) throw new Error(`${name} isn't offered with a fingerprint, so it wasn't downloaded.`);
console.log(`Downloading ${Math.round(file.size / 1e6)} MB: ${name}`);
const bytes = Buffer.from(await (await fetch(file.browser_download_url)).arrayBuffer());
if (file.digest !== `sha256:${createHash("sha256").update(bytes).digest("hex")}`) throw new Error("It arrived damaged. Run this again.");
rmSync(folder, { recursive: true, force: true });
mkdirSync(`${folder}/${VERSION}`, { recursive: true });
writeFileSync(`${folder}/${name}`, bytes);
const tar = process.platform === "win32" ? `${process.env.SystemRoot}\\System32\\tar.exe` : "tar";
execFileSync(tar, ["-xf", `${folder}/${name}`, "-C", `${folder}/${VERSION}`]);
rmSync(`${folder}/${name}`);
console.log("Done, and its fingerprint matches.");
