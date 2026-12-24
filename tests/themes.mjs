// Takes pictures of Jack in a few themes: node tests/themes.mjs FOLDER
import { sleep, withJack } from "./harness.mjs";

await withJack(async ({ main, bar }) => {
  const set = (key, value) => bar.invoke("change_setting", { key, value });
  await main.run(`document.querySelector('[aria-label=Settings]').click()`);
  for (const [theme, shape, colour, icon] of [["duck-pond-light", "cat", "#ef3e36", "stripes"], ["sorty-glass-dark", "arrow", "#ff7a1a", "split"], ["sorty-glass-light", "ghost", "#7a5cff", "split"]]) {
    await set("theme", theme);
    await set("pointer_shape", shape);
    await set("pointer_colour", colour);
    await set("icon_style", icon);
    await sleep(500);
    await main.run(`document.querySelector("main").scrollTop = 330`);
    await sleep(400);
    await main.picture(`theme-${theme}`);
    await bar.invoke("plugin:event|emit", { event: "lesson", payload: { kind: "answer", say: "A LUT changes every colour in your clip at once, like a filter.", sources: [], next: ["Show me how to add one"] } });
    await sleep(500);
    await bar.picture(`bar-${theme}`);
    await bar.invoke("plugin:event|emit", { event: "lesson", payload: { kind: "ended" } });
    await bar.invoke("plugin:event|emit", { event: "summon" });
    await sleep(600);
    await bar.picture(`ask-${theme}`);
  }
});
