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
const edge = spawn("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", [`--user-data-dir=${join(folder, "profile")}`, "--no-first-run", "--inprivate", "--new-window", "--window-size=1300,850", `file:///${page.replaceAll("\\", "/")}`]);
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
    await bar.invoke("ask_jack", { window: target.id, goal: WISH.slice(10) }); // never the window in front, which may be the person's own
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

    // How exactly to do it, and talking in the middle of a step.
    const why = () => bar.run(`news.filter(n=>n.kind==="step").at(-1)?.why ?? ""`);
    const took = await bar.until(`(news.filter(n=>n.kind==="step").at(-1)?.why ?? "").length > 25`, 15000);
    check("it explains how", took !== null, `after ${took} ms: ${await why()}`);
    const before = await why();
    await emit("heard", "Hey Jack, what is a sketch?");
    await bar.until(`(news.filter(n=>n.kind==="step").at(-1)?.why ?? "") !== ${JSON.stringify(before)}`, 15000);
    check("a question gets an answer, and the step stays", (await why()) !== before && (await bar.run(`news.filter(n=>n.kind==="step").at(-1).say`)) === step.say, await why());
    await bar.run(`news.length=0`);
    await emit("heard", "Done.");
    await bar.until(`news.some(n=>n.kind==="step"&&n.step>1)`, 15000);
    const second2 = await bar.run(`news.find(n=>n.kind==="step"&&n.step>1)?.say`);
    await bar.run(`news.length=0`);
    await emit("heard", "That was too fast.");
    // The details of the step on the screen may still arrive first.
    await bar.until(`news.some(n=>n.kind==="step"&&n.say===${JSON.stringify(step.say)})`, 15000);
    const again = await bar.run(`news.filter(n=>n.kind==="step").at(-1)?.say`);
    check("“too fast” shows the step before again", again === step.say && second2 !== step.say, `${step.say} → ${second2} → ${again}`);
    await bar.invoke("stop_everything");
    await sleep(500);

    // A huge story, in one breath.
    const talk = "You know, I have been thinking about this for weeks and my friend said I should just buy one, but I like making things myself and it is more fun that way. ";
    const STORY = `Hey Jack, okay so listen. ${talk}I want to make a knob for the encoder on my keyboard. ${talk}It has to be 28 mm wide. ${talk}The height should be 13 mm because the case is not very deep. ${talk}${talk}Please don't round the top edge, I like it when it is sharp. ${talk}There should be a small arrow on the top so I can see where it points. ${talk}${talk}And around the side I want grooves for my fingers. ${talk}The hole should only be 9 mm deep. ${talk}${talk}I will print it in black.`;
    await bar.run(`news.length=0`);
    await bar.invoke("ask_jack", { window: target.id, goal: STORY.slice(10) }); // never the window in front, which may be the person's own
    await bar.until(`news.some(n=>n.waiting||n.kind==="problem"||n.kind==="answer")`, 110000);
    const news = await bar.run(`news`), big = news.find((n) => n.waiting);
    const lines = big?.parts.join("\n") ?? "";
    console.log(`${STORY.length} letters, ${news.filter((n) => n.kind === "plan").length} looks at the plan on the way\n   heard: ${big?.heard.join(" · ")}\n   - ${big?.parts.join("\n   - ")}`);
    check("nothing in a huge story gets lost", /28 mm/.test(lines) && /13 mm/.test(lines) && /9 mm deep/.test(lines) && /arrow/i.test(lines) && /groove/i.test(lines) && !/Round the top/.test(lines), big ? "" : JSON.stringify(news.slice(-3)));
    await bar.invoke("stop_everything");
    await sleep(500);
  });
} finally {
  // Only this test's own browser, by its profile folder.
  execSync(`powershell -NoProfile -Command "Get-CimInstance Win32_Process -Filter \\"Name='msedge.exe'\\" | Where-Object { $_.CommandLine -like '*${folder.split(/[\\/]/).pop()}*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }"`);
}
