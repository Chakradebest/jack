// Whole lessons in a real, empty Blender: a pretend student clicks where Jack points, and
// Blender itself says whether the goal was reached. The real mouse is never moved.
// Run: node tests/blender.mjs [number of the first goal] [how many]
import { spawn } from "node:child_process";
import { check, sleep, withJack } from "./harness.mjs";

const GOALS = [
  ["put a ball in my scene", "'Sphere' in D.objects"],
  ["get rid of the cube", "'Cube' not in D.objects"],
  ["add sunlight", "any(l.type=='SUN' for l in D.lights)"],
  ["see what the camera sees", "view.view_perspective=='CAMERA'"],
  ["duplicate the cube", "'Cube.001' in D.objects"],
  ["give the cube a mirror", "any(m.type=='MIRROR' for m in D.objects['Cube'].modifiers)"],
  ["make the cube look smooth without changing its shape", "D.objects['Cube'].data.polygons[0].use_smooth"],
  ["i want to edit the shape of the cube", "O.active.mode=='EDIT'"],
  ["add some text", "'Text' in D.objects"],
  ["give the cube more detail", "any(m.type=='SUBSURF' for m in O.active.modifiers) or O.active.mode=='EDIT' and (O.active.update_from_editmode() or len(O.active.data.polygons)>6)"],
  // Not in Jack's guide word for word.
  ["hide the cube", "D.objects['Cube'].hide_get()"],
  ["add a monkey head", "'Suzanne' in D.objects"],
  ["put a cone in the scene", "'Cone' in D.objects"],
  ["select everything", "all(o.select_get() for o in O)"],
  ["add a plane for the floor", "'Plane' in D.objects"],
  // From the Learn page: it must also be ticked off afterwards.
  ["Delete something", "'Cube' not in D.objects", "blender"],
];
const [from = 1, many = GOALS.length] = process.argv.slice(2).map(Number);
process.argv.length = 2;

const blender = spawn("C:/Program Files/Blender Foundation/Blender 5.0/blender.exe", ["--factory-startup", "--enable-event-simulate", "--python", "tests/blender_student.py"]);
const said = [];
blender.stdout.on("data", (d) => said.push(...String(d).split(/\r?\n/).filter((l) => /^(DONE|IS)/.test(l))));
const ask = async (command) => {
  said.length = 0;
  if (command) blender.stdin.write(command + "\n");
  for (let i = 0; i < 400 && !said.length; i++) await sleep(50);
  return said[0];
};

try {
  await ask();
  await withJack(async ({ bar, overlay }) => {
    await bar.invoke("change_setting", { key: "speak", value: "false" });
    await bar.invoke("change_setting", { key: "web", value: "false" });
    if (process.env.JACK_MODEL) await bar.invoke("change_setting", { key: "model", value: process.env.JACK_MODEL });
    const { ok: open } = await bar.invoke("windows_to_look_at");
    const target = open.find((w) => w.app.includes("Blender"));
    await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
      return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push({...e.payload,at:performance.now()}))}).then(()=>true)})()`);
    const times = [];
    for (const [goal, reached, course] of GOALS.slice(from - 1, from - 1 + many)) {
      await ask("reset");
      await sleep(700);
      await bar.run(`news.length=0`);
      const began = await bar.run(`performance.now()`);
      const trail = [];
      const started = await bar.invoke(...(course ? ["start_lesson", { course, lesson: goal }] : ["ask_jack", { window: target.id, goal }]));
      if (started.error) trail.push(started.error);
      let ok = false, last = began, seen = 0;
      while (trail.length < 9 && !ok) {
        let now;
        for (let i = 0; i < 500 && !now; i++) {
          now = (await bar.run(`news`)).slice(seen).find((n) => ["step", "check", "answer", "problem", "done", "ended"].includes(n.kind));
          if (!now) await sleep(40);
        }
        if (!now) { trail.push("nothing for 20 s"); break; }
        seen = (await bar.run(`news`)).findIndex((n) => n.at === now.at) + 1;
        times.push(now.at - last);
        trail.push(`${now.say ?? now.message ?? now.kind}${now.kind === "step" && !now.mark && now.action !== "do" ? " (no mark)" : ""} ${((now.at - last) / 1000).toFixed(1)}s`);
        if (now.kind !== "step") break;
        if (now.mark) {
          const r = now.mark.rect;
          blender.stdin.write(`click ${Math.round(r.x + r.w / 2)} ${Math.round(r.y + r.h / 2)}\n`);
        }
        await sleep(800);
        ok = (await ask("is " + reached)) === "IS True";
        last = await bar.run(`performance.now()`);
        await bar.invoke("tell_lesson", { nudge: "next" });
      }
      ok ||= (await ask("is " + reached)) === "IS True";
      check(`"${goal}"`, ok, "\n        " + trail.join("  →  "));
      if (course) {
        await bar.until(`news.some(n=>n.kind==="check")`, 8000);
        await bar.invoke("tell_lesson", { nudge: "next" }); // "Is that what you wanted?" Yes.
        await sleep(600);
        const all = (await bar.invoke("courses")).ok;
        check("the lesson is ticked off", all.find((c) => c.id === course).done.includes(goal));
      }
      await bar.invoke("stop_everything");
      await sleep(400);
    }
    times.sort((a, b) => a - b);
    console.log(`steps: ${times.length}, typical wait ${(times[times.length >> 1] / 1000).toFixed(1)} s, longest ${(times.at(-1) / 1000).toFixed(1)} s`);
  });
} finally {
  blender.kill();
}
