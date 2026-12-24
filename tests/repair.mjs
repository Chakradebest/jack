// Ends the AI engine in the middle of things, and checks that Jack starts it again by itself.
import { execSync } from "node:child_process";
import { check, withJack } from "./harness.mjs";

await withJack(async ({ bar }) => {
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
    return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
  const ask = async (goal, during) => {
    await bar.run(`news.length=0`);
    await bar.invoke("ask_jack", { window: null, goal });
    await during?.();
    const ms = await bar.until(`news.some(n=>["answer","problem"].includes(n.kind))`, 60000);
    return [await bar.run(`news.at(-1)?.kind`), ms];
  };
  // Only the engine that belongs to this test's Jack folder.
  const end = () => execSync(`powershell -NoProfile -Command "Get-Process llama-server | ? { $_.Path -like '*\\Desktop\\Jack\\*' } | Stop-Process -Force"`);
  check("first answer", (await ask("what is a layer"))[0] === "answer");
  end();
  let [kind, ms] = await ask("what is a mask");
  check("answers after the engine died between questions", kind === "answer", `${ms} ms`);
  [kind, ms] = await ask("what is a keyframe", end);
  check("answers after the engine died during a question", kind === "answer", `${ms} ms`);
});
