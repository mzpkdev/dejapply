import { expect, test } from "vitest";

import { moveItem, removeAt, replaceAt } from "./list.ts";

test("moveItem moves and clamps without mutating", () => {
  const list = ["a", "b", "c"];
  expect(moveItem(list, 0, 1)).toEqual(["b", "a", "c"]);
  expect(moveItem(list, 2, 0)).toEqual(["c", "a", "b"]);
  expect(moveItem(list, 1, 9)).toEqual(["a", "c", "b"]);
  expect(moveItem(list, 5, 0)).toEqual(["a", "b", "c"]);
  expect(list).toEqual(["a", "b", "c"]);
});

test("removeAt and replaceAt", () => {
  expect(removeAt(["a", "b", "c"], 1)).toEqual(["a", "c"]);
  expect(replaceAt(["a", "b"], 1, "x")).toEqual(["a", "x"]);
});
