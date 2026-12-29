// Something goes wrong halfway: Jack has to say how to clear it up, and then find another way.
// Needs Blender, with a pretend student inside it. Run: node tests/recover.mjs
import { spawn } from "node:child_process";
import { check, sleep, withJack } from "./harness.mjs";

const blender = spawn("C:/Program Files/Blender Foundation/Blender 5.0/blender.exe", ["--factory-startup", "--enable-event-simulate", "--python", "tests/blender_student.py"]);
const said = [];
blender.stdout.on("data", (d) => said.push(...String(d).split(/\r?\n/).filter((l) => /^(DONE|IS)/.test(l))));
const ask = async (command) => {
  said.length = 0;
  if (command) blender.stdin.write(command + "\n");
  for (let i = 0; i < 200 && !said.length; i++) await sleep(50);
  return said[0];
};
const CASES = [
  // what to ask for, what goes wrong, and what they say about it
  ["put a ball in my scene", "D.objects.new('Wrong', D.meshes.new_from_object(O.active)) and [C.scene.collection.objects.link(D.objects['Wrong']), setattr(D.objects['Wrong'], 'location', (3, 0, 0))]", "It made a second cube next to the first one instead of a ball."],
  ["make the cube bigger", "setattr(O.active, 'scale', (1, 1, 0.1))", "Now it is completely flat, that is wrong."],
  ["add sunlight", null, "I can't find that anywhere."],
];
try {
  await ask();
  await withJack(async ({ bar }) => {
    await bar.invoke("change_setting", { key: "speak", value: "false" });
    await bar.invoke("change_setting", { key: "web", value: "false" });
    let target;
    for (let i = 0; i < 40 && !target; i++, await sleep(250)) target = (await bar.invoke("windows_to_look_at")).ok.find((w) => w.app.includes("Blender"));
    await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
      return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
    const next = async (after) => {
      const started = Date.now();
      await bar.until(`news.some(n=>n.kind==="step"&&n.step>${after}||["problem","check"].includes(n.kind))`, 40000);
      await sleep(2500); // the details come a moment later
      const step = await bar.run(`news.filter(n=>n.kind==="step"&&n.step>${after}||n.kind==="problem").at(-1)`);
      console.log(`   ${((Date.now() - started - 2500) / 1000).toFixed(1)} s  ${step?.say ?? step?.message}\n          ${step?.why ?? ""}`);
      return step;
    };
    for (const [goal, wrong, words] of CASES) {
      await ask("reset");
      await sleep(700);
      await bar.run(`news.length=0`);
      console.log(`"${goal}"`);
      await bar.invoke("ask_jack", { window: target.id, goal });
      const first = await next(0);
      if (wrong) console.log("  ", await ask("is " + wrong));
      await sleep(600);
      console.log(`   They say: ${words}`);
      await bar.invoke("tell_lesson", { nudge: { add: words } });
      const fix = await next(first.step);
      let other = fix;
      if (wrong) {
        check("it says how to clear it up", /undo|Ctrl|delete/i.test(fix?.say ?? "") && /left this behind/.test(fix.why), fix?.say);
        await ask("reset");
        await sleep(500);
        await bar.invoke("tell_lesson", { nudge: "next" });
        other = await next(fix.step);
      }
      check("then it tries another way", other?.kind === "step" && other.say !== first.say && !/undo that/.test(other.say), `${first.say} → ${other?.say}`);
      await bar.invoke("stop_everything");
      await sleep(400);
    }
  });
} finally {
  blender.kill();
}
