// Jack hears a long wish, shows what it understood, waits, and takes in what is added.
// Uses a page that looks like a Part Studio, in an Edge window of its own. Nothing is clicked there.
// Run: node tests/listening.mjs [folder for pictures of the bar]
import { spawn, execSync } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { check, sleep, withJack } from "./harness.mjs";

const folder = mkdtempSync(join(tmpdir(), "jack-listening-"));
const page = join(folder, "page.html");
writeFileSync(page, `<title>Test knob | Part Studio 1</title><body style="margin:0;font:14px sans-serif"><div style="background:#ddd;padding:8px">Sketch &nbsp; Search tools...</div><div style="padding:12px">Features (4)<br>Default geometry<br>&nbsp;Origin<br>&nbsp;Top<br>&nbsp;Front<br>&nbsp;Right<br><br>Parts (0)</div>`);
const edge = spawn("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", [`--user-data-dir=${join(folder, "profile")}`, "--no-first-run", "--new-window", "--window-size=1300,850", `file:///${page.replaceAll("\\", "/")}`]);
const WISH = "Hey Jack, so I have this little amplifier and the old knob broke, so I want a new one for the volume. The shaft is 6 millimetres and has a flat side. The old one was 22 wide I think, and it was quite tall, like 18. Oh, and it should have a little dent on top for my finger.";
try {
  await sleep(4500);
  await withJack(async ({ bar }) => {
    await bar.invoke("change_setting", { key: "speak", value: "false" });
    await bar.invoke("change_setting", { key: "web", value: "false" });
    const target = (await bar.invoke("windows_to_look_at")).ok.find((w) => w.title.includes("Test knob"));
    check("the test page is open", !!target);
    await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
      return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
    const emit = (event, payload) => bar.run(`window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event:${JSON.stringify(event)},payload:${JSON.stringify(payload)}}).then(()=>true)`);
    const text = () => bar.run(`document.querySelector('.bar')?.innerText ?? ""`);
    const plan = async (what) => {
      const took = await bar.until(`news.some(n=>["plan","problem","answer"].includes(n.kind))`, 60000);
      const p = await bar.run(`news.find(n=>n.kind==="plan")`);
      console.log(`${what}, after ${(took / 1000).toFixed(1)} s\n   heard: ${p?.heard.join(" · ")}\n   facts: ${p?.facts}\n   - ${p?.parts.join("\n   - ")}`);
      return p;
    };

    await emit("ears", "listening");
    await emit("hearing", WISH.slice(0, 130));
    await sleep(400);
    check("its words are shown while they talk", (await text()).includes("the old knob broke") && !(await text()).includes("Hey Jack"));
    await bar.picture("talking");
    await emit("ears", "waiting");
    await emit("heard", WISH);
    const first = await plan("a long wish");
    const all = first?.parts.join("\n") ?? "";
    check("its sizes are in the plan", /22 mm wide/.test(all) && /18 mm high/.test(all) && !/20 mm wide|15 mm high/.test(all));
    check("so is the extra", /dent/i.test(all) && /^Save/.test(first.parts.at(-1)));
    await sleep(3500);
    check("it waits before it starts", !(await bar.run(`news.some(n=>n.kind==="step"||n.kind==="looking")`)));
    await bar.picture("plan");

    await bar.run(`news.length=0`);
    await emit("heard", "Hey Jack, and please don't round the top edge, and make it 25 wide instead.");
    const second = await plan("something added");
    const now = second?.parts.join("\n") ?? "";
    check("the addition is in, and nothing got lost", /25 mm wide/.test(now) && /18 mm high/.test(now) && /dent/i.test(now) && !/Round the top/.test(now));
    check("it is still showing", (await text()).includes("Start"));

    await bar.run(`news.length=0`);
    await emit("heard", "Yes, start.");
    await bar.until(`news.some(n=>n.kind==="step")`, 30000);
    const step = await bar.run(`news.find(n=>n.kind==="step")`);
    check("then it begins", step?.part?.number === 1, step?.say);
    await bar.invoke("stop_everything");
    await sleep(500);
  });
} finally {
  // Only this test's own browser, by its profile folder.
  execSync(`powershell -NoProfile -Command "Get-CimInstance Win32_Process -Filter \\"Name='msedge.exe'\\" | Where-Object { $_.CommandLine -like '*${folder.split(/[\\/]/).pop()}*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }"`);
}
