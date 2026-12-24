import { expect, test } from "vitest";
import { understand } from "./spoken";

test.each([
  ["Done.", "next"], ["I did it!", "next"], ["I've done that", "next"], ["Okay, next.", "next"],
  ["That's not right.", "wrong"], ["It didn’t work.", "wrong"], ["Pause", "pause"], ["Hold on.", "pause"],
  ["Yes!", "next"], ["Not yet.", "wrong"], ["Hey Jack, stop.", "end"], ["Never mind.", "end"],
])("in a lesson, %s means %s", (words, nudge) => {
  expect(understand(words, true)).toEqual({ nudge });
});

test("longer sentences are goals, even in a lesson", () => {
  expect(understand("Hey Jack, stop the video from shaking.", true)).toEqual({ goal: "stop the video from shaking." });
  expect(understand("Show me how to add a title when I'm done", true)).toHaveProperty("goal");
});

test("outside a lesson everything is a goal", () => {
  expect(understand("Next", false)).toEqual({ goal: "Next" });
});
