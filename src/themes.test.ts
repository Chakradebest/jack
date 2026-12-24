import { expect, test } from "vitest";
import { contrast, mix } from "./colour";
import { SHAPES } from "./shapes";
import { STYLES } from "./icon";
import { COLOURS } from "./SettingsPage";
import { bend, TINT } from "./liquid";
import { soften } from "./liquid-touch";
import { themeColours, THEMES } from "./themes";

test("a pulled drop gives way less and less, and never far", () => {
  expect(soften(10)).toBeGreaterThan(0);
  expect(soften(40) - soften(30)).toBeLessThan(soften(20) - soften(10));
  expect(Math.abs(soften(-4000))).toBeLessThanOrEqual(9);
});

test.each(["liquid-dark", "liquid-light", "sorty-glass-dark", "sorty-glass-light"])("%s stays readable over black and over white", (name) => {
  const [, ground, ink] = THEMES[name];
  for (const behind of ["#000000", "#ffffff"]) expect(contrast(ink, mix(behind, ground, TINT))).toBeGreaterThan(4.5);
});

test("glass bends light most near its edge, and not at all in the middle", () => {
  expect(bend(2, 18)).toBeGreaterThan(bend(10, 18));
  expect(bend(10, 18)).toBeGreaterThan(0);
  expect(bend(18, 18)).toBe(0);
});

test.each(Object.entries(THEMES))("%s is easy to read everywhere", (_, theme) => {
  const c = themeColours(theme);
  for (const surface of [c.ground, c.raised]) {
    expect(contrast(c.ink, surface)).toBeGreaterThan(7);
    for (const colour of [c.soft, c.action, c.seeing, c.thinking, c.stop]) expect(contrast(colour, surface)).toBeGreaterThan(4.5);
  }
  expect(contrast(c["on-primary"], c.primary)).toBeGreaterThan(4.5);
  // Titles and quiet text also stand on the frame.
  expect(contrast(c.ink, c.frame)).toBeGreaterThan(7);
  expect(contrast(c.soft, c.frame)).toBeGreaterThan(4.4);
});

test("there is plenty to choose from, and every character's tip is on the target", () => {
  for (const all of [THEMES, SHAPES, STYLES]) expect(Object.keys(all).length).toBeGreaterThanOrEqual(20);
  expect(new Set(COLOURS.map(([hex]) => hex)).size).toBeGreaterThanOrEqual(20);
  for (const { body } of Object.values(SHAPES)) expect(body.startsWith("M3 3")).toBe(true);
});
