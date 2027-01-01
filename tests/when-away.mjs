// Runs tests only while nobody is using this PC, because their windows appear on the screen.
// node tests/when-away.mjs "blender.mjs 1 8" "project.mjs" ...
import { execSync, spawnSync } from "node:child_process";

const away = () => Number(execSync(`powershell -NoProfile -Command "Add-Type 'using System;using System.Runtime.InteropServices;public class I{[StructLayout(LayoutKind.Sequential)]struct L{public uint s,t;}[DllImport(\\"user32.dll\\")]static extern bool GetLastInputInfo(ref L l);public static uint S(){var l=new L();l.s=8;GetLastInputInfo(ref l);return ((uint)Environment.TickCount-l.t)/1000;}}'; [I]::S()"`));
const until = Date.now() + 100 * 60000;
for (const test of process.argv.slice(2)) {
  while (away() < 150) {
    if (Date.now() > until) { console.log("Nobody was away long enough."); process.exit(1); }
    await new Promise((r) => setTimeout(r, 20000));
  }
  const [file, ...rest] = test.split(" ");
  console.log(`== ${test}, ${new Date().toTimeString().slice(0, 5)}`);
  console.log(spawnSync("node", [`tests/${file}`, ...rest], { encoding: "utf8", timeout: 345000 }).stdout.split("\n").filter((l) => /^(pass|FAIL|All|   heard|steps|[0-9]+ (failed|steps))|AI |same (true|false)|→|\||Blender:|stops|\[[89]\/9/.test(l)).join("\n"));
}
