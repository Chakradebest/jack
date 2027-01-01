import { expect, test } from "vitest";
import { goesOn, together, understand } from "./spoken";

test.each([
  ["Done.", "next"], ["I did it!", "next"], ["I've done that", "next"], ["Okay, next.", "next"],
  ["That's not right.", "wrong"], ["It didn’t work.", "wrong"], ["Pause", "pause"], ["Hold on.", "pause"],
  ["Yes!", "next"], ["Go back.", "back"], ["That was too fast!", "back"], ["Hey Jack, previous step", "back"], ["Hey Jack, start.", "next"], ["Go ahead!", "next"], ["No, that's all.", "next"], ["Yes, start", "next"], ["Not yet.", "wrong"], ["Hey Jack, stop.", "end"], ["Never mind.", "end"],
])("in a lesson, %s means %s", (words, nudge) => {
  expect(understand(words, true)).toEqual({ nudge });
});

test("longer sentences are goals, even in a lesson", () => {
  expect(understand("Hey Jack, stop the video from shaking.", true)).toEqual({ goal: "stop the video from shaking." });
  expect(understand("Show me how to add a title when I'm done", true)).toHaveProperty("goal");
});

test("what is added keeps the wish", () => {
  expect(together("Make a knob.", "and it should be 25 mm wide")).toBe("Make a knob. And it should be 25 mm wide");
  expect(together("", "Make a knob")).toBe("Make a knob");
});

test("outside a lesson everything is a goal", () => {
  expect(understand("Next", false)).toEqual({ goal: "Next" });
});

test("what starts with \"and\" belongs to the question before", () => {
  expect(goesOn("And what about the other one?")).toBe(true);
  expect(goesOn("Hey Jack, but it is black.")).toBe(true);
  expect(goesOn("Android phones")).toBe(false);
  expect(goesOn("Add a title")).toBe(false);
});
