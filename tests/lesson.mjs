// Tests a whole lesson: Jack teaches a pretend editor that reports no controls to
// Windows, and a pretend student clicks exactly where the tip of Jack's pointer rests.
//
// Build first:  npx tauri build --debug --no-bundle
// Then run:     node tests/lesson.mjs [folder for pictures of Jack's pages]
import { spawn } from "node:child_process";
import { check, sleep, withJack } from "./harness.mjs";

const GOAL = "Add a cinematic title to my timeline";
const editor = spawn("python", ["tests/practice_app.py"]);
const clicks = [];
editor.stdout.on("data", (d) => clicks.push(...String(d).trim().split(/\r?\n/)));

await withJack(async ({ bar, overlay }) => {
  let target;
  for (let i = 0; i < 40 && !target; i++) {
    const { ok = [] } = await bar.invoke("windows_to_look_at");
    target = ok.find((w) => w.title === "Practice Editor");
    await sleep(100);
  }
  check("the practice app is found", !!target);
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  if (process.env.JACK_MODEL) await bar.invoke("change_setting", { key: "model", value: process.env.JACK_MODEL });
  await bar.invoke("change_setting", { key: "web", value: "false" }); // stay quiet during tests
  const refused = await bar.invoke("ask_jack", { window: 1, goal: GOAL });
  check("a made-up window is refused", !!refused.error);

  await bar.invoke("ask_jack", { window: target.id, goal: GOAL });
  const state = `document.querySelector('.overlay').dataset.state`;
  let step = 0, right = 0, declined = 0;
  const wanted = ["Effects", "Titles", "Cinematic", "Add to timeline"];
  while (step < 9 && !clicks.includes("goal reached")) {
    step++;
    const began = Date.now();
    // A new step number means a new answer; then wait for the pointer to arrive.
    const there = await overlay.until(`document.querySelector('.overlay').dataset.step==='${step}' && ['there','gone'].includes(${state})`, 60000);
    if (there === null) break;
    await sleep(900); // let the pointer settle
    const now = await overlay.run(`(()=>{const o=document.querySelector('.overlay'),r=o.querySelector('.outline-mark').getBoundingClientRect(),m=new DOMMatrix(getComputedStyle(o.querySelector('.pointer')).transform);
      return {say:o.querySelector('.bubble-say').innerText,why:o.querySelector('.bubble-why')?.innerText,state:o.dataset.state,level:o.dataset.level,
      x:m.e*devicePixelRatio,y:m.f*devicePixelRatio,w:r.width*devicePixelRatio,h:r.height*devicePixelRatio}})()`);
    await overlay.picture(`lesson-${step}`);
    if (now.state !== "there") {
      declined++;
      console.log(`  step ${step}: "${now.say}" no mark (${there} ms)`);
      await bar.invoke("tell_lesson", { nudge: "wrong" });
      continue;
    }
    const before = clicks.length;
    editor.stdin.write(`${Math.round(now.x)} ${Math.round(now.y)}\n`);
    await sleep(300);
    const hit = clicks[before]?.replace("clicked ", "") ?? "nothing";
    const good = wanted[right] === hit;
    if (good) right++;
    console.log(`  step ${step}: "${now.say}" (${now.why}) [${now.level} ${Math.round(now.w)}x${Math.round(now.h)}] landed on: ${hit} (${Date.now() - began} ms)`);
    await bar.invoke("tell_lesson", { nudge: "next" });
  }
  check("the student reached the goal by following the pointer", clicks.includes("goal reached"), `(${right} of 4 clicks right, ${declined} declined)`);
  await sleep(6000);
  await bar.invoke("tell_lesson", { nudge: "next" }); // "Is that what you wanted?" Yes.
  const done = await overlay.until(`${state}==='gone'`, 60000);
  check("the pointer leaves when the lesson is over", done !== null);
  await bar.invoke("stop_everything");
});
