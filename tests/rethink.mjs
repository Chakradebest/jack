// Says "that's wrong" again and again. Jack must find another way each time, and never come
// back to one that failed. Needs Blender. Nothing is clicked.
import { spawn } from "node:child_process";
import { check, sleep, withJack } from "./harness.mjs";

const blender = spawn("C:/Program Files/Blender Foundation/Blender 5.0/blender.exe", ["--factory-startup", "--python-expr", "import bpy; bpy.context.preferences.view.show_splash=False"]);
try {
  await sleep(6000);
  await withJack(async ({ bar }) => {
    await bar.invoke("change_setting", { key: "speak", value: "false" });
    await bar.invoke("change_setting", { key: "web", value: "false" });
    let target;
    for (let i = 0; i < 40 && !target; i++, await sleep(250)) target = (await bar.invoke("windows_to_look_at")).ok.find((w) => w.app.includes("Blender"));
    await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
      return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
    for (const goal of ["delete the cube", "make the cube red"]) {
      await bar.run(`news.length=0`);
      await bar.invoke("ask_jack", { window: target.id, goal });
      const ideas = [];
      let step = 0; // a step comes twice when its place is found a moment after its words
      for (let i = 0; i < 5; i++) {
        const fresh = `news.find(n=>n.kind==="step"&&n.step>${step}||["check","problem"].includes(n.kind))`;
        if ((await bar.until(fresh, 30000)) === null) break;
        const idea = await bar.run(fresh);
        step = idea.step ?? step;
        ideas.push(idea.say ?? idea.kind);
        if (idea.kind === "problem") break;
        await bar.invoke("tell_lesson", { nudge: "wrong" });
      }
      const plain = ideas.map((i) => i.toLowerCase().replace(/[^a-z0-9]/g, ""));
      check(`"${goal}": ${ideas.length} different ideas`, ideas.length >= 4 && new Set(plain).size === plain.length, "\n        " + ideas.join("  |  "));
      await bar.invoke("stop_everything");
      await sleep(500);
    }
  });
} finally {
  blender.kill();
}
