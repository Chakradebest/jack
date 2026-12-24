import { bounce, startLiquidTouch } from "./liquid-touch";
import { lensMap } from "./sorty-lens";

// Liquid Glass: bends whatever is behind an element, the way thick curved glass does.
//
// Each piece of glass gets a small picture that says how far every pixel behind it moves.
// The browser does the bending on the graphics card. It works on Jack's own window only: no
// app on Windows may bend the pixels of the apps behind it, so the bar uses Windows' own blur.

const GLASS = "header, .floating, dialog, .composer";
/** How much glass slows light. Window glass is about 1.5. */
const INDEX = 1.5;
/** How much of the theme's own colour is in the glass: enough to read on, whatever is behind it. */
export const TINT = 0.68;
const BEZEL = 18;
const THICKNESS = 34;

/** Height of the curved edge, from 0 at the rim to 1 on the flat top. Apple's corners use this curve too. */
const curve = (t: number) => (1 - (1 - t) ** 4) ** 0.25;

/** How far light is pushed sideways at this distance from the rim, by Snell's law. */
export function bend(distance: number, bezel: number) {
  if (distance >= bezel) return 0;
  const t = Math.max(distance / bezel, 0.01);
  const slope = ((curve(Math.min(t + 0.01, 1)) - curve(t)) / 0.01) * (THICKNESS / bezel) * 0.5;
  const into = Math.atan(slope);
  const inside = Math.asin(Math.sin(into) / INDEX);
  return THICKNESS * curve(t) * Math.tan(into - inside);
}

/** Draws the two pictures for one size: how pixels move, and where the edge catches light. */
function draw(width: number, height: number, radius: number) {
  const [w, h] = [Math.round(width), Math.round(height)];
  const r = Math.min(radius, w / 2, h / 2);
  const bezel = Math.min(BEZEL, h / 2.2);
  const pushes = Array.from({ length: Math.ceil(bezel) + 1 }, (_, d) => bend(d, bezel));
  const most = Math.max(...pushes, 1);
  const canvas = () => Object.assign(document.createElement("canvas"), { width: w, height: h });
  const [moves, lights] = [canvas(), canvas()];
  const [mc, lc] = [moves.getContext("2d")!, lights.getContext("2d")!];
  const [move, light] = [mc.createImageData(w, h), lc.createImageData(w, h)];
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const at = (y * w + x) * 4;
      // Direction and distance to the nearest edge of a rounded rectangle.
      const [px, py] = [x + 0.5 - w / 2, y + 0.5 - h / 2];
      const [qx, qy] = [Math.abs(px) - (w / 2 - r), Math.abs(py) - (h / 2 - r)];
      const corner = Math.hypot(Math.max(qx, 0), Math.max(qy, 0));
      const inside = r - corner - Math.min(Math.max(qx, qy), 0);
      let [nx, ny] = corner > 0 ? [Math.max(qx, 0) / corner, Math.max(qy, 0) / corner] : qx > qy ? [1, 0] : [0, 1];
      nx *= Math.sign(px);
      ny *= Math.sign(py);
      const d = Math.min(Math.max(inside, 0), bezel);
      const [low, part] = [Math.floor(d), d % 1];
      const push = inside < bezel ? (pushes[low] * (1 - part) + (pushes[low + 1] ?? 0) * part) / most : 0;
      move.data.set([127.5 - nx * push * 127, 127.5 - ny * push * 127, 128, 255], at);
      // One light at the top left, and a weaker reflection opposite it.
      const facing = -(nx * 0.55 + ny * 0.83);
      const shine = inside < 2.4 ? (facing > 0 ? facing ** 2 * 0.85 : facing ** 4 * 0.5) * (1 - Math.max(inside, 0) / 2.4) : 0;
      light.data.set([255, 255, 255, shine * 255], at);
    }
  }
  mc.putImageData(move, 0, 0);
  lc.putImageData(light, 0, 0);
  return { moves: moves.toDataURL(), lights: lights.toDataURL(), most };
}

/** Sorty's settings for the same idea: a wider edge that bends far more, and splits colours more. */
const SORTY = { edge: 33, strength: 187, split: 0.12, splay: 0.25 };
let kind: "jack" | "sorty" = "jack";

function drawSorty(width: number, height: number, radius: number) {
  const small = Math.min(width, height);
  const most = Math.min(SORTY.strength, (small * 1.8) / (1 + SORTY.split) / 1.35) / 2;
  const map = lensMap({ width, height, radius, edge: Math.min(SORTY.edge, small / 2.1), splay: SORTY.splay });
  const canvas = Object.assign(document.createElement("canvas"), { width, height });
  const image = canvas.getContext("2d")!.createImageData(width, height);
  image.data.set(map);
  canvas.getContext("2d")!.putImageData(image, 0, 0);
  // Its light comes from the rim in glass.css.
  return { moves: canvas.toDataURL(), lights: "", most };
}

/** Glass doesn't fade in: it starts to bend light as it arrives, and settles like a spring. */
function arrive(filter: SVGElement) {
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const maps = [...filter.querySelectorAll("feDisplacementMap")].map((m) => [m, Number(m.getAttribute("scale"))] as const);
  bounce(0, 1, 320, 22, (share) => maps.forEach(([m, full]) => m.setAttribute("scale", String(full * Math.min(share, 1.35)))));
}

let count = 0;
const pieces = new Map<Element, { filter: SVGElement; stop: () => void }>();
let shelf: SVGSVGElement | null = null;
let watcher: MutationObserver | null = null;

/** Only Chromium, which Windows uses, can bend what is behind an element. */
const CAN_BEND = navigator.userAgent.includes("Chrome/");

function shape(element: HTMLElement, filter: SVGElement) {
  if (!CAN_BEND) return void (element.style.backdropFilter = "blur(14px) saturate(1.6)");
  const { offsetWidth: w, offsetHeight: h } = element;
  if (w < 24 || h < 24) return;
  const { moves, lights, most } = (kind === "sorty" ? drawSorty : draw)(w, h, parseFloat(getComputedStyle(element).borderTopLeftRadius) || 0);
  const split = kind === "sorty" ? SORTY.split : 0.06;
  const image = (name: string, picture: string) =>
    `<feImage href="${picture}" x="0" y="0" width="${w}" height="${h}" preserveAspectRatio="none" result="${name}"/>`;
  // Glass bends blue a little more than red, which gives real glass its faint coloured edge.
  const colour = (name: string, strength: number, keep: string) =>
    `<feDisplacementMap in="soft" in2="moves" scale="${most * 2 * strength}" xChannelSelector="R" yChannelSelector="G" result="${name}0"/>
     <feColorMatrix in="${name}0" values="${keep}" result="${name}"/>`;
  filter.innerHTML = `${image("moves", moves)}${lights && image("lights", lights)}
    <feGaussianBlur in="SourceGraphic" stdDeviation="${kind === "sorty" ? 2 : 1.6}" result="soft"/>
    ${colour("red", 1 - split, "1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0")}
    ${colour("green", 1, "0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0")}
    ${colour("blue", 1 + split, "0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0")}
    <feBlend in="red" in2="green" mode="screen" result="two"/><feBlend in="two" in2="blue" mode="screen" result="bent"/>
    ${lights && `<feBlend in="lights" in2="bent" mode="screen"/>`}`;
  const first = !element.style.backdropFilter;
  element.style.backdropFilter = `url(#${filter.id}) saturate(${kind === "sorty" ? 1.8 : 1.5})`;
  if (first) arrive(filter);
}

function add(element: HTMLElement) {
  const filter = document.createElementNS("http://www.w3.org/2000/svg", "filter");
  filter.id = `liquid-${++count}`;
  filter.setAttribute("color-interpolation-filters", "sRGB");
  for (const [key, value] of Object.entries({ x: "0", y: "0", width: "100%", height: "100%" })) filter.setAttribute(key, value);
  shelf!.append(filter);
  const resized = new ResizeObserver(() => shape(element, filter));
  resized.observe(element);
  pieces.set(element, { filter, stop: () => resized.disconnect() });
}

function refresh() {
  for (const element of document.querySelectorAll<HTMLElement>(GLASS)) if (!pieces.has(element)) add(element);
  for (const [element, piece] of pieces) if (!element.isConnected) remove(element, piece);
}

function remove(element: Element, piece: { filter: SVGElement; stop: () => void }) {
  piece.stop();
  piece.filter.remove();
  (element as HTMLElement).style.backdropFilter = "";
  pieces.delete(element);
}

/** Turns every control layer in this window into glass, or back. */
export function wearGlass(wanted: "jack" | "sorty" | null) {
  // Windows' "Transparency effects" switch turns it off, and solid colours take over.
  const on = !!wanted && !matchMedia("(prefers-reduced-transparency: reduce)").matches;
  const changed = on && wanted !== kind;
  if (on) {
    kind = wanted;
    document.documentElement.dataset.glass = kind;
    startLiquidTouch();
  } else {
    delete document.documentElement.dataset.glass;
  }
  document.documentElement.style.setProperty("--tint", `${TINT * 100}%`);
  if (on === !!watcher) {
    // The other kind of glass: the same pieces, drawn again.
    if (changed) for (const [element, { filter }] of pieces) shape(element as HTMLElement, filter);
    return;
  }
  if (!on) {
    watcher!.disconnect();
    watcher = null;
    for (const [element, piece] of pieces) remove(element, piece);
    shelf!.remove();
    return;
  }
  shelf = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  shelf.setAttribute("style", "position:absolute;width:0;height:0");
  shelf.setAttribute("aria-hidden", "true");
  document.body.append(shelf);
  watcher = new MutationObserver(refresh);
  watcher.observe(document.body, { childList: true, subtree: true });
  refresh();
}
