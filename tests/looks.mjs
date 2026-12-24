// Shows Jack's pointer and bar with made-up steps, to judge how they look.
// No AI and no screen capture. Run: node tests/looks.mjs FOLDER
import { sleep, withJack } from "./harness.mjs";

await withJack(async ({ bar, overlay, main }) => {
  const say = (payload) => overlay.invoke("plugin:event|emit", { event: "lesson", payload });
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  for (const [name, ground, ink] of [["dark", "#232326", "#3a3a40"], ["light", "#f3f3f5", "#d9d9de"]]) {
    await overlay.run(`document.documentElement.style.background='repeating-linear-gradient(180deg, ${ground} 0 46px, ${ink} 46px 48px)'`);
    for (const [level, rect] of [
      ["confirmed", { x: 420, y: 300, w: 190, h: 54 }],
      ["likely", { x: 900, y: 500, w: 160, h: 48 }],
      ["area", { x: 700, y: 140, w: 130, h: 96 }],
    ]) {
      await say({ kind: "step", step: 2, say: "Click Titles", why: "Your titles live here.", mark: { rect, level }, from: [1200, 900] });
      await sleep(120);
      if (level === "confirmed") await overlay.picture(`${name}-flight`);
      await sleep(1700);
      await overlay.picture(`${name}-${level}`);
    }
  }
  await bar.run(`document.body.style.background='#4a5560'`);
  await sleep(300);
  await bar.picture("bar-step");
  await bar.invoke("plugin:event|emit", { event: "ears", payload: "listening" });
  await sleep(200);
  await bar.picture("bar-listening");
  await bar.invoke("plugin:event|emit", { event: "ears", payload: "waiting" });
  await say({ kind: "answer", say: "A LUT is a small file that changes every colour in your clip at once, like a filter. Editors use one to give footage a look quickly, then fine-tune by hand.", sources: ["example.com"], next: ["Show me how to add one", "Where do I find free LUTs?"] });
  await sleep(500);
  await bar.picture("bar-answer");
  await say({ kind: "ended" });
  await sleep(300);
  await overlay.invoke("plugin:event|emit", { event: "summon" });
  await sleep(500);
  await bar.picture("bar-ask");
  await main.run(`document.querySelector("[aria-label=Settings]").click()`);
  await sleep(500);
  await main.picture("settings");
});
