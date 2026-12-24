import type { Settings } from "./engine";
import { jackColours } from "./Pointer";
import { shapeOf } from "./shapes";

/** Name, tile, background and character colour. "jack" is the colour you chose; "on" is readable on it. */
type Style = { name: string; tile?: "square" | "circle"; back?: string; figure: string; extra?: "ring" | "split" | "stripes" | "grid" | "twin" | "close" };
export const STYLES: Record<string, Style> = {
  bare: { name: "Just the character", figure: "jack" },
  colour: { name: "Your colour", tile: "square", back: "jack", figure: "on" },
  dark: { name: "Black", tile: "square", back: "#10141d", figure: "jack" },
  light: { name: "White", tile: "square", back: "#ffffff", figure: "jack" },
  "round-colour": { name: "Round, your colour", tile: "circle", back: "jack", figure: "on" },
  "round-dark": { name: "Round, black", tile: "circle", back: "#10141d", figure: "jack" },
  "round-light": { name: "Round, white", tile: "circle", back: "#ffffff", figure: "jack" },
  ring: { name: "Ring", tile: "circle", back: "#10141d", figure: "jack", extra: "ring" },
  split: { name: "Two-tone", tile: "square", back: "jack", figure: "on", extra: "split" },
  stripes: { name: "Stripes", tile: "square", back: "jack", figure: "on", extra: "stripes" },
  grid: { name: "Blueprint", tile: "square", back: "#0f3a8a", figure: "#ffffff", extra: "grid" },
  twin: { name: "Twin", tile: "square", back: "#10141d", figure: "jack", extra: "twin" },
  close: { name: "Close-up", tile: "square", back: "jack", figure: "on", extra: "close" },
  navy: { name: "Navy", tile: "square", back: "#0b1f4d", figure: "#ffffff" },
  forest: { name: "Forest", tile: "square", back: "#0f3d2e", figure: "#d7f5e3" },
  plum: { name: "Plum", tile: "square", back: "#3a1248", figure: "#ffd9f2" },
  ember: { name: "Ember", tile: "square", back: "#4a100c", figure: "#ffb38a" },
  slate: { name: "Slate", tile: "square", back: "#475063", figure: "#ffffff" },
  sand: { name: "Sand", tile: "square", back: "#f1e4cf", figure: "#3b2a1a" },
  sky: { name: "Sky", tile: "square", back: "#cfe6ff", figure: "#0b3d91" },
  mint: { name: "Mint", tile: "square", back: "#c9f5e1", figure: "#0b5c43" },
  rose: { name: "Rose", tile: "square", back: "#ffd6de", figure: "#a3123a" },
};

/** Draws Jack's app icon from the chosen character, colour and style. */
export function drawIcon(settings: Settings, size: number, ears: "off" | "waiting" | "listening" = "waiting") {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const c = canvas.getContext("2d")!;
  const shape = shapeOf(settings.pointer_shape);
  const { tile, back, figure, extra } = STYLES[settings.icon_style] ?? STYLES.bare;
  const mine = jackColours(settings) as Record<string, string>;
  const real = (name = "") => (name === "jack" ? mine["--color-jack"] : name === "on" ? mine["--color-on-jack"] : name);
  // Grey always means Jack can't hear.
  const [paper, colour] = ears === "off" ? ["#3a404c", tile ? "#a9b0bd" : "#8e94a0"] : [real(back), real(figure)];
  c.scale(size / 24, size / 24);
  c.lineJoin = c.lineCap = "round";

  if (tile) {
    const edge = new Path2D();
    if (tile === "circle") edge.arc(12, 12, 11.5, 0, 7);
    else edge.roundRect(0.5, 0.5, 23, 23, 5.6);
    c.fillStyle = paper;
    c.fill(edge);
    c.save();
    c.clip(edge);
    c.fillStyle = "rgb(0 0 0 / 0.16)";
    c.strokeStyle = "rgb(255 255 255 / 0.28)";
    if (extra === "split") c.fill(new Path2D("M24 0V24H0Z"));
    if (extra === "stripes") for (let x = -20; x < 24; x += 7) c.fill(new Path2D(`M${x} 24 ${x + 24} 0H${x + 27.5}L${x + 3.5} 24Z`));
    if (extra === "grid") {
      c.lineWidth = 0.5;
      for (let at = 4; at < 24; at += 4) c.stroke(new Path2D(`M${at} 0V24M0 ${at}H24`));
    }
    c.restore();
    if (extra === "ring") {
      c.strokeStyle = colour;
      c.lineWidth = 1.7;
      c.beginPath();
      c.arc(12, 12, 9.9, 0, 7);
      c.stroke();
    }
  }

  const body = new Path2D(shape.body);
  const paint = (style: string, width: number) => {
    c.fillStyle = c.strokeStyle = style;
    c.lineWidth = width;
    c.fill(body);
    c.stroke(body);
  };
  function draw(scale: number, x = 0, y = 0) {
    c.save();
    c.translate(12 - 12 * scale + x, 12 - 12.2 * scale + y);
    c.scale(scale, scale);
    if (!tile) paint("white", 5.4);
    paint(colour, 2.6);
    // Eyes and lines are holes, so what is behind shows through them.
    c.fillStyle = c.strokeStyle = tile ? paper : mine["--color-on-jack"];
    c.lineWidth = 1.6;
    if (shape.line) c.stroke(new Path2D(shape.line));
    for (const [ex, ey] of shape.eyes ?? []) {
      c.beginPath();
      c.ellipse(ex, ey, 1.3, 1.8, 0, 0, 7);
      c.fill();
    }
    c.restore();
  }
  c.save();
  if (extra === "close") {
    c.clip((() => { const p = new Path2D(); p.roundRect(0.5, 0.5, 23, 23, 5.6); return p; })());
    draw(1.25, 4, 4);
  } else if (extra === "twin") {
    c.globalAlpha = 0.4;
    draw(0.56, 3, 3);
    c.globalAlpha = 1;
    draw(0.56, -2, -2);
  } else {
    draw(!tile ? 0.98 : extra === "ring" ? 0.5 : tile === "circle" ? 0.6 : 0.68);
  }
  c.restore();

  if (ears === "listening") {
    for (const [style, radius] of [["white", 5], ["#0a6cff", 3.7]] as const) {
      c.fillStyle = style;
      c.beginPath();
      c.arc(18.8, 18.8, radius, 0, 7);
      c.fill();
    }
  }
  return canvas;
}
