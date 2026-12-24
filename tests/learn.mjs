// Tests Memory and Learn in the real app, with the real AI. Uses its own empty data folder.
import { check, sleep, withJack } from "./harness.mjs";

await withJack(async ({ main, bar }) => {
  const text = () => main.run(`document.querySelector('main').innerText`);
  const open = (name) => main.run(`document.querySelector('header button[aria-label="${name}"]').click()`);
  const fill = async (selector, words) => {
    await main.run(`document.querySelector(${JSON.stringify(selector)}).focus()`);
    await main.call("Input.insertText", { text: words });
  };
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
    return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
  const say = async (goal) => {
    await bar.run(`news.length=0`);
    await bar.invoke("ask_jack", { window: null, goal });
    await bar.until(`news.some(n=>["answer","problem"].includes(n.kind))`, 40000);
    return bar.run(`news.at(-1)`);
  };

  await open("Memory");
  await main.until(`document.querySelector('[aria-label="Something to remember"]')`);
  await fill('[aria-label="Something to remember"]', "My favourite colour is teal");
  await main.click("Remember");
  check("something typed is remembered", (await main.until(`document.querySelector('[aria-label="Change this memory"]')?.value.includes('teal')`)) !== null);
  check("something said is remembered", (await say("remember that I edit vertical videos")).kind === "answer" && (await main.until(`document.querySelectorAll('[aria-label="Change this memory"]').length===2`)) !== null);
  check("a password is refused", (await say("remember that my password is hunter2")).kind === "problem");
  const answer = await say("what is my favourite colour?");
  check("it uses what it remembers", /teal/i.test(answer.say), answer.say);
  await main.picture("memory");
  await main.run(`document.querySelector('[aria-label^="Forget: My"]').click()`);
  await main.until(`document.querySelector('dialog[open]')`);
  check("forgetting asks first", (await main.run(`document.querySelectorAll('[aria-label="Change this memory"]').length`)) === 2);
  await main.click("Delete", "document.querySelector('dialog')");
  check("then it is gone", (await main.until(`document.querySelectorAll('[aria-label="Change this memory"]').length===1`)) !== null);

  await open("Learn");
  await main.until(`document.querySelector('[role="checkbox"]')`);
  await main.picture("learn");
  await main.run(`document.querySelector('[role="checkbox"]').click()`);
  check("a lesson can be ticked", (await main.until(`document.querySelector('nav').innerText.includes('1 of ')`)) !== null);
  const missing = await main.invoke("start_lesson", { course: "photoshop", lesson: "Crop" });
  check("asks to open the app first", missing.error?.includes("Open Photoshop"), missing.error);
  await fill("#subject", "tying knots");
  await main.run(`document.querySelector('[aria-label="Make a course"]').click()`);
  const made = await main.until(`document.querySelector('nav li')?.innerText.match(/0 of/) && document.querySelector('[title="Delete this course"]')`, 45000);
  check("makes a course about anything", made !== null, `${made} ms`);
  console.log((await text()).split("\n").filter((l) => !/^(Start|\d+ of)/.test(l)).slice(-16).join(" | "));
  await main.picture("course");
  await main.run(`document.querySelector('.send.mt-5').click()`);
  const taught = await main.until(`document.querySelector('main').innerText.length>500 && !document.querySelector('header [role="status"]').innerText.match(/Think|Answer|Wak/)`, 45000);
  check("teaches a lesson in a chat", taught !== null);
  console.log("   " + (await text()).replace(/\s+/g, " ").slice(-420));
  await sleep(200);
});
