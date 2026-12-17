import { expect, test } from "vitest";

import { employer, formatBytes, formatRange, formatSalary, isStatus } from "./format.ts";

test("salary ranges read naturally", () => {
  const base = { contract: "b2b", currency: "PLN", period: "month" } as const;
  expect(formatSalary({ ...base, min: 20000, max: 26000 }).amount).toMatch(
    /^20.000–26.000 PLN \/ month$/,
  );
  expect(formatSalary({ ...base, min: 20000, max: null }).amount).toMatch(/^from 20.000 PLN/);
  expect(formatSalary({ ...base, min: null, max: null }).amount).toBe("undisclosed PLN / month");
  expect(formatSalary({ ...base, min: 1, max: 2 }).contract).toBe("B2B");
});

test("employer line covers agencies", () => {
  expect(employer({ company: "Acme", agency: null })).toBe("Acme");
  expect(employer({ company: "Acme", agency: "Hays" })).toBe("Acme · via Hays");
  expect(employer({ company: null, agency: "Hays" })).toBe("Hays (employer not named)");
});

test("helpers", () => {
  expect(isStatus("no_response")).toBe(true);
  expect(isStatus("ghosted")).toBe(false);
  expect(isStatus("constructor")).toBe(false);
  expect(formatBytes(2048)).toBe("2 KB");
});

test("date ranges", () => {
  expect(formatRange("2021-03", null)).toBe("2021-03 – present");
  expect(formatRange("2019", "2022")).toBe("2019 – 2022");
  expect(formatRange(null, null)).toBe("");
});
