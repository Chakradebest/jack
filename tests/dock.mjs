// Checks where Jack's bar is: gone when idle, just above the taskbar when open.
import { check, sleep, withJack } from "./harness.mjs";

await withJack(async ({ bar }) => {
  const where = async () => {
    const [p, s, v] = await Promise.all(["inner_position", "inner_size", "is_visible"].map((c) => bar.invoke(`plugin:window|${c}`, { label: "bar" })));
    return { x: p.ok.x, y: p.ok.y, w: s.ok.width, h: s.ok.height, visible: v.ok };
  };
  const send = (event, payload) => bar.invoke("plugin:event|emit", { event, payload });
  const screen = await bar.run(`({w:window.screen.width*devicePixelRatio,h:window.screen.availHeight*devicePixelRatio})`);
  const above = (b) => b.visible && b.y + b.h <= screen.h && b.y + b.h > screen.h - 40 && b.x + b.w <= screen.w && b.x + b.w > screen.w - 40;
  await sleep(500);
  check("idle: nothing on screen", !(await where()).visible);
  await send("ears", "listening");
  await sleep(500);
  const listening = await where();
  check("listening: small, bottom right", above(listening), JSON.stringify(listening));
  await send("ears", "waiting");
  await sleep(500);
  check("done listening: gone again", !(await where()).visible);
  await send("summon");
  await sleep(700);
  check("open: bottom right", above(await where()));
  await bar.run(`document.querySelector('[aria-label="Close Jack"]').click()`);
  await sleep(500);
  check("the X closes it", !(await where()).visible);
  await send("summon");
  await sleep(700);
  await send("dismiss");
  await sleep(500);
  check("clicking the icon again closes it", !(await where()).visible);
  await send("summon");
  await sleep(700);
  await bar.run(`window.dispatchEvent(new Event("blur"))`);
  await sleep(500);
  check("clicking elsewhere closes it", !(await where()).visible);
  await send("lesson", { kind: "answer", say: "word ".repeat(40), sources: [], next: [] });
  await sleep(700);
  const tall = await where();
  check("a long answer grows upwards", above(tall) && tall.h > listening.h, JSON.stringify(tall));
  await send("lesson", { kind: "ended" });
  await sleep(500);
  check("ended: gone again", !(await where()).visible);
});
