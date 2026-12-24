// What a new person sees: node tests/setup.mjs [FOLDER for pictures]
// Starts the light download, pauses it, and checks that it carries on. Uses about 100 MB.
process.env.JACK_TEST_NEW = "1";
const { check, sleep, withJack } = await import("./harness.mjs");

await withJack(async ({ main }) => {
  const said = `document.querySelector('main').innerText`;
  check("a new person is asked to choose", (await main.until(`${said}.includes('Choose your Jack')`, 5000)) !== null);
  await main.picture("setup");
  await main.run(`document.querySelectorAll('[name=edition]')[1].click()`);
  await main.click("Download and start");
  check("the download shows its progress", (await main.until(`/[1-9]%, .* of 4\\.2 GB/.test(${said})`, 60000)) !== null);
  await main.picture("setup-running");
  await main.click("Pause");
  check("pausing says it will carry on", (await main.until(`${said}.includes('carries on from here')`, 8000)) !== null);
  const before = await main.run(said);
  await main.click("Download and start");
  const share = await main.until(`/[1-9]%, .* of 4\\.2 GB/.test(${said})`, 15000);
  check("it carries on instead of starting again", share !== null && share < 6000, `${share} ms`);
  await main.click("Pause");
  await sleep(1500);
});
