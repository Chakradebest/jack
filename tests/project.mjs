// A whole project in real Blender, and nobody ever says "done": Jack has to notice it.
// Run: node tests/project.mjs ["what to ask for"]
import { spawn } from "node:child_process";
import { check, sleep, withJack } from "./harness.mjs";

const GOAL = process.argv[2] ?? "help me make a simple table";
process.argv.length = 2;
const blender = spawn("C:/Program Files/Blender Foundation/Blender 5.0/blender.exe", ["--factory-startup", "--enable-event-simulate", "--python", "tests/blender_student.py"]);
const said = [];
blender.stdout.on("data", (d) => said.push(...String(d).split(/\r?\n/).filter((l) => /^(DONE|IS)/.test(l))));
const ask = async (command) => {
  said.length = 0;
  if (command) blender.stdin.write(command + "\n");
  for (let i = 0; i < 300 && !said.length; i++) await sleep(50);
  return said[0];
};
/** Turns "press G, then Z, type 0.5 and press Enter" into keys. */
const keysIn = (text) => {
  const keys = [];
  for (const [, key, number] of text.matchAll(/press ([A-Z])\b|(?<=, then )([A-Z])\b|type (-?[\d.]+)/g).map((m) => [0, m[1] ?? m[2], m[3]]))
    keys.push(...(key ? [key] : [...number]));
  if (/enter/i.test(text)) keys.push("RET");
  return keys;
};

const began = Date.now();
try {
  await ask();
  await withJack(async ({ bar }) => {
    await bar.invoke("change_setting", { key: "speak", value: "false" });
    await bar.invoke("change_setting", { key: "web", value: "false" });
    let target;
    for (let i = 0; i < 40 && !target; i++, await sleep(250)) target = (await bar.invoke("windows_to_look_at")).ok.find((w) => w.app.includes("Blender"));
    await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
      return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push({...e.payload,at:performance.now()}))}).then(()=>true)})()`);
    await ask("reset");
    await sleep(600);
    await bar.invoke("ask_jack", { window: target.id, goal: GOAL });
    let seen = 0, steps = 0, alone = 0, last;
    while (Date.now() - began < 300000) {
      const news = await bar.run(`news.slice(${seen})`);
      seen += news.length;
      for (const n of news) {
        if (n.kind === "plan") console.log(`${n.parts.length} parts. ${n.facts}\n   ${n.parts.join("\n   ")}`);
        if (n.kind === "plan" && n.waiting) await bar.invoke("tell_lesson", { nudge: "next" });
        if (n.kind === "hit") alone++;
        if (["check", "problem", "done", "ended", "answer"].includes(n.kind)) last = n;
      }
      const step = news.filter((n) => n.kind === "step").at(-1);
      if (step) {
        steps++;
        console.log(`${((Date.now() - began) / 1000).toFixed(0).padStart(4)} s  ${step.part ? `[${step.part.number}/${step.part.total}]` : ""} ${step.say}${step.mark ? ` (${step.mark.level})` : ""}`);
        await sleep(700);
        const keys = keysIn(step.say.replace(/^P/, "p").replace(/^T/, "t"));
        if (step.mark && step.action !== "do" && step.action !== "type") {
          const r = step.mark.rect;
          blender.stdin.write(`click ${Math.round(r.x + r.w / 2)} ${Math.round(r.y + r.h / 2)}\n`);
          await sleep(500);
          // The real mouse never moved, so this click has to be reported.
          await bar.invoke("tell_lesson", { nudge: "next" });
        } else if (keys.length) blender.stdin.write(`keys ${keys.join(" ")}\n`);
      }
      if (last) break;
      await sleep(150);
    }
    if (last?.kind !== "check") console.log("Blender:", await ask("say [(o.name, [round(v, 2) for v in o.location], o.select_get()) for o in O], [k.idname for k in W.windows[0].modal_operators]"));
    const log = (await bar.invoke("activity")).ok ?? [];
    console.log("stops:", log.map((l) => l.what).filter((w) => w.startsWith("Stopped")).join(", ") || "none");
    console.log(`${steps} steps, ${alone} noticed without being told, ended with ${JSON.stringify(last?.kind)} ${last?.message ?? ""} after ${((Date.now() - began) / 1000).toFixed(0)} s`);
    check("it reached the end of the project by itself", last?.kind === "check");
    if (/table/.test(GOAL)) check("Blender has a joined table", (await ask("is len([o for o in D.objects if o.type=='MESH'])==1 and len(D.meshes)>=1 and any(len(o.data.vertices)>=40 for o in D.objects if o.type=='MESH')")) === "IS True");
    await bar.invoke("stop_everything");
  });
} finally {
  blender.kill();
}
