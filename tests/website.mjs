// Recognises a website by its title, and plans a whole project in it. Opens a page of its own
// in Edge with a separate, empty profile. Nothing is clicked.
import { spawn, execSync } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { check, sleep, withJack } from "./harness.mjs";

const folder = mkdtempSync(join(tmpdir(), "jack-website-"));
const page = join(folder, "page.html");
writeFileSync(page, `<title>Test knob | Part Studio 1</title><body style="margin:0;font:14px sans-serif"><div style="background:#ddd;padding:8px">Sketch &nbsp; Search tools...</div><div style="padding:12px">Features (4)<br>Default geometry<br>&nbsp;Origin<br>&nbsp;Top<br>&nbsp;Front<br>&nbsp;Right<br><br>Parts (0)</div>`);
const edge = spawn("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", [`--user-data-dir=${join(folder, "profile")}`, "--no-first-run", "--inprivate", "--new-window", "--window-size=1300,850", `file:///${page.replaceAll("\\", "/")}`]);
try {
  await sleep(4500);
  await withJack(async ({ bar }) => {
    await bar.invoke("change_setting", { key: "speak", value: "false" });
    await bar.invoke("change_setting", { key: "web", value: "false" });
    const target = (await bar.invoke("windows_to_look_at")).ok.find((w) => w.title.includes("Test knob"));
    check("the test page is open", !!target, target?.app);
    await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
      return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
    for (const [goal, least, most = 12] of [["help me make an EC11 encoder knob", 7], ["i need a wall hook that holds a 20 mm broom handle", 3], ["draw a circle of 30 mm", 0, 3], ["i need a knob for my volume control", 7], ["make a plate with four M3 holes", 4, 5], ["round this edge", 0, 2]]) {
      await bar.run(`news.length=0`);
      const began = Date.now();
      await bar.invoke("ask_jack", { window: target.id, goal });
      await bar.until(`news.some(n=>["plan","step","problem","answer"].includes(n.kind))`, 60000);
      if (await bar.run(`news.some(n=>n.waiting)`)) await bar.invoke("tell_lesson", { nudge: "next" });
      await bar.until(`news.some(n=>["step","problem","answer"].includes(n.kind))`, 60000);
      const all = await bar.run(`news`);
      const plan = all.find((n) => n.kind === "plan"), step = all.find((n) => n.kind === "step");
      check(`"${goal}"`, step && (plan?.parts.length ?? 0) >= least && (plan?.parts.length ?? 0) <= most, `${((Date.now() - began) / 1000).toFixed(1)} s, ${plan?.parts.length ?? "no"} parts\n   ${plan ? plan.facts + "\n   - " + plan.parts.join("\n   - ") : ""}\n   first: ${step?.say}`);
      await bar.invoke("stop_everything");
      await sleep(400);
    }
  });
} finally {
  // Only this test's own browser, by its profile folder.
  execSync(`powershell -NoProfile -Command "Get-CimInstance Win32_Process -Filter \\"Name='msedge.exe'\\" | Where-Object { $_.CommandLine -like '*${folder.split(/[\\/]/).pop()}*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }"`);
}
