// Runs one lesson in a real app and writes each step to a log, while a person (or
// Claude) does the clicking. Run: node tests/live.mjs "window title" "goal" LOGFILE
import { appendFileSync, writeFileSync } from "node:fs";
import { check, sleep, withJack } from "./harness.mjs";

const [title, goal, log] = process.argv.slice(2);
process.argv.length = 2;
const write = (line) => { appendFileSync(log, line + "\n"); console.log(line); };
writeFileSync(log, "");
await withJack(async ({ bar }) => {
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  await bar.invoke("change_setting", { key: "web", value: "false" });
  await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
    return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
  const { ok: open } = await bar.invoke("windows_to_look_at");
  const target = open.find((w) => w.title.includes(title));
  if (!target) return check("the app is open", false, open.map((w) => w.app).join(", "));
  const started = await bar.invoke("ask_jack", { window: target.id, goal });
  if (started.error) return check("the lesson starts", false, started.error);
  const began = Date.now();
  for (let over = false; !over && Date.now() - began < 9 * 60000; await sleep(150)) {
    for (const n of await bar.run(`news.splice(0)`)) {
      write(`${((Date.now() - began) / 1000).toFixed(1)}s ${JSON.stringify(n)}`);
      over ||= ["check", "done", "ended", "problem"].includes(n.kind);
    }
  }
  write("LESSON OVER");
});
