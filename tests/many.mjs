// Asks many questions in a row, to find problems that happen only now and then.
import { check, sleep, withJack } from "./harness.mjs";

await withJack(async ({ bar }) => {
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  await bar.invoke("change_setting", { key: "web", value: "false" });
  await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
    return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
  const times = [];
  let failed = 0;
  for (const word of "layer mask keyframe codec render bitrate vector raster shader mesh texture gamma alpha easing preset proxy timeline clip fade crop".split(" ").flatMap((w) => [`what is a ${w}`, `explain ${w} simply`])) {
    await bar.run(`news.length=0`);
    const began = Date.now();
    await bar.invoke("ask_jack", { window: null, goal: word });
    const got = await bar.until(`news.some(n=>["answer","problem","ended"].includes(n.kind))`, 45000);
    const kind = await bar.run(`news.at(-1)?.kind`);
    times.push(Date.now() - began);
    if (got === null || kind !== "answer") console.log(`  "${word}": ${kind} after ${times.at(-1)} ms (problem ${++failed})`);
    if (times.length % 10 === 0) await sleep(1500); // sometimes a pause, so the engine starts to leave
  }
  times.sort((a, b) => a - b);
  check(`${times.length} answers in a row`, !failed, `typical ${times[times.length >> 1]} ms, slowest ${times.at(-1)} ms`);
});
