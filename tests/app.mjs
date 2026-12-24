// Tests chat, history, settings and safety in the real app.
//
// Build first:  npx tauri build --debug --no-bundle
// Then run:     node tests/app.mjs [folder for pictures of Jack's pages]
import { check, sleep, withJack } from "./harness.mjs";

await withJack(async ({ main }) => {
  const said = `document.querySelector('main').innerText`;
  const idle = `/Ready|Asleep/.test(document.querySelector('[role=status]').innerText)`;
  await main.picture("1-start");

  // Chat
  await main.type("In one short sentence, what is a layer mask?");
  await main.enter();
  const first = await main.until(`document.querySelectorAll('[data-from=assistant]').length===1`, 120000);
  check("answer arrives", first !== null, `(first words after ${first} ms)`);
  check("answer finishes", (await main.until(idle, 60000)) !== null);
  await main.picture("2-answer");

  // Memory of the conversation, and stopping
  await main.type("Write a detailed story of about 900 words about a lighthouse keeper. I want the full length.");
  await main.enter();
  await main.until(`document.querySelectorAll('[data-from=assistant]').length===2`, 60000);
  await sleep(150);
  await main.click("Stop");
  const stopped = await main.until(`${said}.includes('Stopped.')`, 5000);
  check("stop button ends the answer", stopped !== null, `(${stopped} ms)`);
  const length = await main.run(`${said}.length`);
  await sleep(700);
  check("nothing more is written after stopping", (await main.run(`${said}.length`)) === length);

  // Deleting asks first
  await main.run(`document.querySelector('[aria-label^="Delete "]').click()`);
  check("deleting asks first", (await main.until(`document.querySelector('dialog[open]')`, 3000)) !== null);
  await main.picture("3-approval");
  await main.click("Cancel", "document.querySelector('dialog')");
  await sleep(300);
  check("cancel keeps the chat", await main.run(`!!document.querySelector('[aria-label^="Delete "]')`));
  await main.run(`document.querySelector('[aria-label^="Delete "]').click()`);
  await main.until(`document.querySelector('dialog[open]')`, 3000);
  await main.click("Stop");
  check("emergency stop closes a waiting request", (await main.until(`!document.querySelector('dialog[open]')`, 3000)) !== null);
  check("a cancelled approval can't be used", await main.run(
    `window.__TAURI_INTERNALS__.invoke('answer_request',{id:2,allow:true}).then(()=>false,()=>true)`));
  await main.run(`document.querySelector('[aria-label^="Delete "]').click()`);
  await main.until(`document.querySelector('dialog[open]')`, 3000);
  await main.click("Delete", "document.querySelector('dialog')");
  check("approving deletes the chat", (await main.until(`!document.querySelector('[aria-label^="Delete "]')`, 3000)) !== null);

  // The other pages
  await main.run(`document.querySelector('[aria-label=Help]').click()`);
  check("help opens", (await main.until(`${said}.includes('How do I close Jack?')`, 3000)) !== null);
  await main.picture("help");
  await main.run(`document.querySelector('[aria-label=Settings]').click()`);
  check("settings list what is installed", (await main.until(`${said}.includes('qwen3.5-9b')`, 5000)) !== null);
  check("activity log records the deletion", (await main.until(`${said}.includes('Deleted a conversation')`, 3000)) !== null);
  check("activity log holds no chat text", !(await main.run(`${said}.includes('robot')`)));
  await main.picture("4-settings");
  check("unknown settings are refused", await main.run(
    `window.__TAURI_INTERNALS__.invoke('change_setting',{key:'x',value:'y'}).then(()=>false,()=>true)`));
  const stopKey = await main.run(`window.__TAURI_INTERNALS__.invoke('status').then(s=>s.stop_key_ready)`);
  check("stop key is registered", stopKey === true);

  // The window list: count only, titles are private
  const count = await main.run(`window.__TAURI_INTERNALS__.invoke('windows_to_look_at').then(w=>w.length,e=>String(e))`);
  check("window list works", typeof count === "number", `(${count} windows)`);
  check("a made-up window is refused", await main.run(
    `window.__TAURI_INTERNALS__.invoke('look_at',{window:1}).then(()=>false,()=>true)`));
});
