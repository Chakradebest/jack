import { expect, test } from "vitest";
import { doneSoFar, nextLesson } from "./LearnPage";

const course = { id: "a", name: "A", app: null, parts: [["Beginner", ["one", "two"]], ["Advanced", ["three"]]] as [string, string[]][], done: ["one", "an old lesson"] };

test("continues with the first lesson that isn't done", () => {
  expect(nextLesson(course)).toBe("two");
  expect(nextLesson({ ...course, done: ["one", "two", "three"] })).toBeUndefined();
});
test("counts only lessons that still exist", () => expect(doneSoFar(course)).toBe(1));
