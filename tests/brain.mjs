// Asks Jack different kinds of things and shows what it decides. Uses the real model and web.
import { check, sleep, withJack } from "./harness.mjs";

const ASKS = [
  ["what's a keyframe", "answer"],
  ["hey how are you", "answer"],
  ["who won the most recent Formula 1 world championship", "answer"],
  ["what is the newest version of Blender", "answer"],
  ["blorf the wizzle under", "problem"],
  ["show me how to add a title", "problem"], // no app is open to teach it in
];
await withJack(async ({ bar }) => {
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  if (process.env.JACK_MODEL) await bar.invoke("change_setting", { key: "model", value: process.env.JACK_MODEL });
  await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
    return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
  for (const [goal, wanted] of ASKS) {
    await bar.run(`news.length=0`);
    const began = Date.now();
    await bar.invoke("ask_jack", { window: null, goal });
    let last;
    while (!last && Date.now() - began < 60000) {
      await sleep(100);
      last = await bar.run(`news.find(n=>["answer","problem","done","ended"].includes(n.kind))`);
    }
    check(`"${goal}"`, last?.kind === wanted, `${((Date.now() - began) / 1000).toFixed(1)} s, ${last?.kind}: ${last?.say ?? last?.message} ${last?.sources?.length ? "[" + last.sources + "]" : ""}`);
  }
  const log = (await bar.invoke("activity")).ok ?? [];
  console.log("stops:", log.map((a) => JSON.stringify(a)).filter((a) => a.includes("Stopped")).join(" ") || "none");
});
