import { expect, test } from "vitest";
import { advance, settled, spring } from "./spring";

test("arrives without overshooting, even with uneven frames", () => {
  const s = spring(0, 0.5);
  s.to = 100;
  let highest = 0;
  for (const dt of [0.004, 0.05, 0.016, 0.2, ...Array(200).fill(0.008)]) {
    advance(s, dt);
    highest = Math.max(highest, s.at);
  }
  expect(highest).toBeLessThanOrEqual(100);
  expect(settled(s)).toBe(true);
});

test("a new target halfway keeps the speed", () => {
  const s = spring(0, 0.5);
  s.to = 100;
  advance(s, 0.1);
  const { at, speed } = s;
  s.to = -50;
  advance(s, 0.0001);
  expect(Math.abs(s.at - at)).toBeLessThan(0.2);
  expect(Math.abs(s.speed - speed)).toBeLessThan(5);
});
