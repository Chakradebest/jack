// Asks Jack for the first step in a real app and reports what it would point at.
// Nothing is clicked or changed. Run: node tests/real.mjs "part of window title" "goal" ...
import { check, sleep, withJack } from "./harness.mjs";

const pairs = process.argv.slice(2);
process.argv.length = 2;
await withJack(async ({ bar, overlay }) => {
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  await bar.invoke("change_setting", { key: "web", value: "false" });
  const { ok: open } = await bar.invoke("windows_to_look_at");
  for (let i = 0; i < pairs.length; i += 2) {
    const target = open.find((w) => w.title.includes(pairs[i]));
    if (!target) { check(`${pairs[i]} is open`, false); continue; }
    // Clear the last answer first, so an old one can't be mistaken for a new one.
    await overlay.invoke("plugin:event|emit", { event: "lesson", payload: { kind: "step", step: 0, say: "", why: "", mark: null, from: [0, 0] } });
    const began = Date.now();
    const started = await bar.invoke("ask_jack", { window: target.id, goal: pairs[i + 1] });
    if (started.error) { check(pairs[i], false, started.error); continue; }
    const o = `document.querySelector('.overlay')`;
    await overlay.until(`${o}.dataset.step==='1' && ['there','gone'].includes(${o}.dataset.state)`, 60000);
    await sleep(300);
    const r = await overlay.run(`({say:document.querySelector('.bubble-say').innerText,why:document.querySelector('.bubble-why')?.innerText,state:${o}.dataset.state,level:${o}.dataset.level,style:document.querySelector('.outline-mark').style.cssText})`);
    console.log(`${target.app}: ${pairs[i + 1]}\n  "${r.say}" ${r.why}\n  ${r.state === "there" ? r.level + " " + r.style : "no mark"}  (${Date.now() - began} ms)`);
    await bar.invoke("stop_everything");
    await sleep(500);
  }
});
