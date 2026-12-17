import { expect, test } from "vitest";

import { activity } from "./activity.ts";
test("activity counts applications, not status updates, through today", () => {
  const { counts, days, sent } = activity(
    [
      { appliedOn: "2025-12-26", status: "interviewing" },
      { appliedOn: "2025-12-27", status: "applied" },
      { appliedOn: "2026-01-02", status: "offer" },
      { appliedOn: "2026-01-02", status: "applied" },
      { appliedOn: "2026-01-03", status: "applied" },
    ],
    "2026-01-02",
  );
  expect(sent).toBe(3);
  expect(days.map((day) => day.count)).toEqual([1, 0, 0, 0, 0, 0, 2]);
  expect(counts.get("applied")).toBe(3);
  expect(counts.get("interviewing")).toBe(1);
});
test("quiet week includes leap day", () => {
  const { counts, days, sent } = activity([], "2024-03-01");
  expect(counts.size).toBe(0);
  expect(sent).toBe(0);
  expect(days[5]?.date).toBe("2024-02-29");
});
