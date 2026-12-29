// Asks Jack for whole projects in a Part Studio that is already open in a browser, and shows
// the plan and the first step. Nothing is clicked or changed.
import { check, sleep, withJack } from "./harness.mjs";

const STORY = "I want to make a knob for a rotary encoder. It should be about 20mm wide and I want it to feel nice when I turn it. The encoder has a shaft with a flat side, so the hole has to match that. I will print it on my own printer in black plastic and glue nothing. I have never used this program before, so please explain every step slowly. If something goes wrong, tell me how to undo it because I always forget.";
await withJack(async ({ bar }) => {
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  await bar.invoke("change_setting", { key: "web", value: "false" });
  const target = (await bar.invoke("windows_to_look_at")).ok.find((w) => /Part Studio/.test(w.title));
  check("a Part Studio is open", !!target, target?.app);
  if (!target) return;
  await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
    return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push({...e.payload,at:performance.now()}))}).then(()=>true)})()`);
  for (const goal of ["help me make an EC11 encoder knob", STORY, "start a sketch on the top plane"]) {
    await bar.run(`news.length=0`);
    const began = Date.now();
    await bar.invoke("ask_jack", { window: target.id, goal });
    await bar.until(`news.some(n=>["plan","step","problem","answer"].includes(n.kind))`, 60000);
    if (await bar.run(`news.some(n=>n.waiting)`)) await bar.invoke("tell_lesson", { nudge: "next" });
    await bar.until(`news.some(n=>["step","problem","answer"].includes(n.kind))`, 60000);
    const after = Date.now() - began;
    await sleep(3000); // a place found by sight comes a moment later
    const all = await bar.run(`news`);
    const plan = all.find((n) => n.kind === "plan"), step = all.filter((n) => n.kind === "step").at(-1);
    check(`"${goal.slice(0, 60)}"`, !!step, `${(after / 1000).toFixed(1)} s, ${plan?.parts.length ?? "no"} parts, first: ${step?.say ?? all.at(-1)?.message ?? all.at(-1)?.say} ${step?.mark ? `(${step.mark.level} at ${step.mark.rect.x},${step.mark.rect.y})` : ""}`);
    // Pretend the first step is done, to see what comes next.
    await bar.run(`news.length=0`);
    await bar.invoke("tell_lesson", { nudge: "next" });
    await bar.until(`news.some(n=>n.kind==="step")`, 20000);
    await sleep(2500);
    const next = (await bar.run(`news`)).filter((n) => n.kind === "step").at(-1);
    console.log(`      then: ${next?.say} ${next?.mark ? `(${next.mark.level} at ${next.mark.rect.x},${next.mark.rect.y})` : "(no mark)"}`);
    await bar.invoke("stop_everything");
    await sleep(400);
  }
});
