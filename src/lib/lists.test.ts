import { expect, test } from "vitest";

import { blankToNull, pickKey } from "./lists.ts";

test("pickKey narrows select values", () => {
  const labels = { remote: "Remote", hybrid: "Hybrid" };
  expect(pickKey(labels, "hybrid")).toBe("hybrid");
  expect(pickKey(labels, "")).toBeNull();
});

test("blankToNull", () => {
  expect(blankToNull("  ")).toBeNull();
  expect(blankToNull("2020")).toBe("2020");
});
