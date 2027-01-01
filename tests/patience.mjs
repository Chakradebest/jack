// Jack never interrupts: what it has to say waits until they have finished talking, and what
// they add belongs to the same question. Run: node tests/patience.mjs
import { check, sleep, withJack } from "./harness.mjs";

await withJack(async ({ bar }) => {
  await bar.invoke("change_setting", { key: "speak", value: "false" });
  await bar.invoke("change_setting", { key: "web", value: "false" });
  await bar.run(`(()=>{window.news=[];const t=window.__TAURI_INTERNALS__;
    return t.invoke('plugin:event|listen',{event:'lesson',target:{kind:'Any'},handler:t.transformCallback(e=>news.push(e.payload))}).then(()=>true)})()`);
  const emit = (event, payload) => bar.run(`window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event:${JSON.stringify(event)},payload:${JSON.stringify(payload)}}).then(()=>true)`);
  const answer = `news.find(n=>["answer","problem"].includes(n.kind))`;

  // The model is loaded first, so that the answer would come quickly.
  await bar.invoke("ask_jack", { window: null, goal: "what is a pixel" });
  check("an answer comes", (await bar.until(answer, 60000)) !== null);

  await bar.run(`news.length=0`);
  await bar.invoke("ask_jack", { window: null, goal: "what is a keyframe" });
  await sleep(200);
  await bar.invoke("pretend_talking", { talks: true });
  await sleep(9000);
  check("it says nothing while they talk", !(await bar.run(`!!(${answer})`)));
  await bar.invoke("pretend_talking", { talks: false });
  const took = await bar.until(answer, 5000);
  check("and answers once they stop", took !== null, `after ${took} ms`);

  // They go on, and it becomes one question.
  await bar.run(`news.length=0`);
  await emit("heard", "Hey Jack, what is the biggest planet?");
  await sleep(150);
  await bar.invoke("pretend_talking", { talks: true });
  await sleep(6000);
  await bar.invoke("pretend_talking", { talks: false });
  await emit("heard", "And the smallest one.");
  await bar.until(answer, 30000);
  await sleep(1500);
  const answers = await bar.run(`news.filter(n=>n.kind==="answer").map(n=>n.say)`);
  check("one answer to both halves", answers.length === 1 && /jupiter/i.test(answers[0]) && /mercury/i.test(answers[0]), answers.join(" | "));
  await bar.invoke("stop_everything");
});
