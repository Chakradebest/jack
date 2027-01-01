// Starts the real Jack app for tests and connects to its windows' own web pages.
// It never captures the screen: pictures come from Jack's pages alone.
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// A new port and browser folder each time, so runs never get in each other's way.
const PORT = 9300 + Math.floor(Math.random() * 600);
const pictures = process.argv[2];
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let failures = 0;
export const check = (name, ok, extra = "") => {
  if (!ok) failures++;
  console.log(`${ok ? "pass" : "FAIL"}  ${name} ${extra}`);
};

async function connect(target) {
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, no) => ((socket.onopen = ok), (socket.onerror = no)));
  let next = 0;
  const waiting = new Map();
  const errors = [];
  socket.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) waiting.get(m.id)?.(m);
    if (m.method === "Runtime.exceptionThrown") errors.push(m.params.exceptionDetails.text + " " + (m.params.exceptionDetails.exception?.description ?? JSON.stringify(m.params.exceptionDetails.exception?.value)));
    if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error")
      errors.push(m.params.args.map((a) => a.value ?? a.description).join(" "));
  };
  const call = (method, params = {}) =>
    new Promise((done) => {
      waiting.set(++next, (m) => done(m.result ?? m));
      socket.send(JSON.stringify({ id: next, method, params }));
    });
  await call("Runtime.enable");
  const run = async (expression) =>
    (await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true })).result?.value;
  return {
    call, run, errors,
    async until(expression, ms = 10000) {
      const start = Date.now();
      while (Date.now() - start < ms) {
        if (await run(`!!(${expression})`)) return Date.now() - start;
        await sleep(25);
      }
      return null;
    },
    invoke: (command, args = {}) =>
      run(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)}).then(v=>({ok:v}),e=>({error:String(e)}))`),
    click: (text, scope = "document") =>
      run(`(()=>{const b=[...${scope}.querySelectorAll('button')].find(b=>b.textContent.trim()===${JSON.stringify(text)}&&!b.disabled);b?.click();return !!b})()`),
    async type(text) {
      await run(`document.querySelector('textarea').focus()`);
      await call("Input.insertText", { text });
    },
    async enter() {
      for (const type of ["rawKeyDown", "keyUp"])
        await call("Input.dispatchKeyEvent", { type, key: "Enter", code: "Enter", windowsVirtualKeyCode: 13 });
    },
    async picture(name) {
      if (!pictures) return;
      // Titles of the person's open windows are private: leave them out of pictures.
      await run(`document.querySelectorAll('[aria-label="What Jack sees"] li').forEach(l=>l.style.visibility='hidden')`);
      const shot = await call("Page.captureScreenshot", { format: "png" });
      writeFileSync(join(pictures, `${name}.png`), Buffer.from(shot.data, "base64"));
    },
  };
}

/** Runs `test({ main, bar, overlay })` against a fresh Jack with its own data folder. */
export async function withJack(test) {
  const data = mkdtempSync(join(tmpdir(), "jack-test-"));
  const began = Date.now();
  const app = spawn("src-tauri/target/debug/jack.exe", {
    env: { ...process.env, JACK_TEST_DATA: data, WEBVIEW2_USER_DATA_FOLDER: join(data, "browser"), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` },
    stdio: ["ignore", "inherit", "inherit"],
  });
  let ended = false;
  app.on("exit", () => (ended = true));
  try {
    let pages = [];
    for (let i = 0; i < 300 && pages.length < 3 && !ended; i++) {
      await sleep(50);
      pages = await fetch(`http://127.0.0.1:${PORT}/json`).then((r) => r.json()).catch(() => []);
      pages = pages.filter((p) => p.type === "page");
    }
    if (pages.length < 3) throw new Error("Jack's three windows didn't open");
    const jack = {};
    for (const page of await Promise.all(pages.map(connect))) {
      await page.until(`document.documentElement.dataset.window`);
      jack[await page.run(`document.documentElement.dataset.window`)] = page;
    }
    console.log(`Windows ready after ${Date.now() - began} ms (test build)`);
    // The room stays out of it: a voice in the background would steer the lesson.
    await jack.bar.invoke("change_setting", { key: "microphone", value: "false" });
    await test(jack);
    const errors = Object.values(jack).flatMap((p) => p.errors);
    check("no errors in any window", !errors.length, errors.join(" | "));
  } catch (e) {
    check("test run completed", false, String(e));
  } finally {
    app.kill();
    await sleep(1000);
    rmSync(data, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 });
  }
  console.log(failures ? `${failures} failed` : "All passed");
  process.exitCode = failures ? 1 : 0;
}
