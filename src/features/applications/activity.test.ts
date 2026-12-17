import { expect, test } from "vitest";

import { countByStatus } from "./activity.ts";

test("counts applications by current status", () => {
  const counts = countByStatus([
    { status: "applied" },
    { status: "interviewing" },
    { status: "applied" },
  ]);
  expect(counts.get("applied")).toBe(2);
  expect(counts.get("interviewing")).toBe(1);
  expect(counts.has("offer")).toBe(false);
});

test("no applications yields no status counts", () => {
  expect(countByStatus([]).size).toBe(0);
});
