import { expect, test } from "vitest";

import { statuses } from "../../lib/format.ts";
import { statusFilters, statusOptions } from "./statusOptions.ts";

test("filters and timeline each include every status once", () => {
  for (const options of [statusFilters, statusOptions]) {
    expect(options.map(({ value }) => value).toSorted()).toEqual(statuses.toSorted());
  }
});

test("common outcomes come first in filters while the timeline follows hiring stages", () => {
  expect(statusFilters.slice(0, 3).map(({ value }) => value)).toEqual([
    "applied",
    "no_response",
    "rejected",
  ]);
  expect(statusOptions.slice(0, 3).map(({ value }) => value)).toEqual([
    "applied",
    "screening",
    "interviewing",
  ]);
});
