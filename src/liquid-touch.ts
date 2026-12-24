// From Sorty: everything that can be pressed behaves like a drop of glass. It swells, lights
// up under the pointer, stretches after it, and springs back. glass.css draws the light.

const CONTROLS = ".button, .icon, .suggestion, .choice, .edition";
const FOLLOWS = 0.14;
const FARTHEST = 9;
const STRETCH = 0.012;

/** Gives way less and less, like something elastic. */
export const soften = (distance: number) =>
  Math.sign(distance) * FARTHEST * (1 - Math.exp((-Math.abs(distance) * FOLLOWS) / FARTHEST));

/** A spring that may bounce. Calls `on` until it rests, and returns a way to stop it. */
export function bounce(from: number, to: number, stiffness: number, damping: number, on: (at: number, done: boolean) => void) {
  let [at, speed, last, frame] = [from, 0, performance.now(), 0];
  const tick = (now: number) => {
    // Small steps keep a stiff spring stable, however slow a frame is.
    for (let left = Math.min((now - last) / 1000, 0.05); left > 0; left -= 0.004) {
      speed += (stiffness * (to - at) - damping * speed) * Math.min(left, 0.004);
      at += speed * Math.min(left, 0.004);
    }
    last = now;
    const done = Math.abs(at - to) < 0.002 && Math.abs(speed) < 0.02;
    on(done ? to : at, done);
    if (!done) frame = requestAnimationFrame(tick);
  };
  frame = requestAnimationFrame(tick);
  return () => cancelAnimationFrame(frame);
}

let started = false;
export function startLiquidTouch() {
  if (started) return;
  started = true;
  let held: { element: HTMLElement; x: number; y: number; pull: [number, number] } | null = null;
  let stop = () => {};
  const still = matchMedia("(prefers-reduced-motion: reduce)");

  function light(element: HTMLElement, e: PointerEvent) {
    const box = element.getBoundingClientRect();
    element.style.setProperty("--at-x", `${e.clientX - box.left}px`);
    element.style.setProperty("--at-y", `${e.clientY - box.top}px`);
  }
  function shape(element: HTMLElement, x: number, y: number, pressed: number) {
    // Small things swell more, so that all seem equally soft.
    const swell = 1 + pressed * Math.min(0.09, 5 / Math.max(element.offsetWidth, 40));
    const wide = swell + (Math.abs(x) - Math.abs(y)) * STRETCH;
    const tall = swell + (Math.abs(y) - Math.abs(x)) * STRETCH;
    element.style.transform = `translate(${x}px, ${y}px) scale(${wide}, ${tall})`;
  }
  function letGo() {
    if (!held) return;
    const { element, pull: [x, y] } = held;
    held = null;
    delete element.dataset.held;
    stop();
    stop = bounce(1, 0, 600, 18, (share, done) => {
      if (done) element.style.removeProperty("transform");
      else shape(element, x * share, y * share, share);
    });
  }
  addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || still.matches || !document.documentElement.dataset.glass) return;
    const element = (e.target as Element | null)?.closest<HTMLElement>(CONTROLS);
    if (!element || element.matches(":disabled")) return;
    letGo();
    stop();
    held = { element, x: e.clientX, y: e.clientY, pull: [0, 0] };
    element.dataset.held = "";
    light(element, e);
    stop = bounce(0, 1, 700, 26, (share) => held?.element === element && shape(element, ...held.pull, share));
  }, { capture: true, passive: true });
  addEventListener("pointermove", (e) => {
    if (!held) return;
    light(held.element, e);
    held.pull = [soften(e.clientX - held.x), soften(e.clientY - held.y)];
    shape(held.element, ...held.pull, 1);
  }, { capture: true, passive: true });
  for (const end of ["pointerup", "pointercancel", "blur"]) addEventListener(end, letGo, { capture: true, passive: true });
}
