// "Open Character Map" must open it, and an unknown name must not open anything.
import { execSync } from "node:child_process";
import { check, sleep, withJack } from "./harness.mjs";

const running = () => execSync("tasklist").toString().toLowerCase().includes("charmap.exe");
await withJack(async ({ bar }) => {
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
    return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
  const say = async (goal) => {
    await bar.run(`news.length=0`);
    await bar.invoke("ask_jack", { window: null, goal });
    await bar.until(`news.some(n=>["answer","problem"].includes(n.kind))`, 30000);
    return bar.run(`news.at(-1)`);
  };
  const said = await say("open character map");
  await sleep(2500);
  check("opens an app", said.say === "Opening Character Map." && running(), said.say);
  if (running()) execSync("taskkill /IM charmap.exe");
  const other = await say("open zorblatt");
  check("opens nothing it doesn't know", !other.say?.startsWith("Opening"), other.say ?? other.message);
});
