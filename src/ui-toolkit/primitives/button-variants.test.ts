import { expect, test } from "vitest";

import { buttonClass } from "./button-variants.ts";

test("defaults to a medium secondary button", () => {
  const cls = buttonClass();
  expect(cls).toContain("hover:bg-zinc-100");
  expect(cls).toContain("px-3");
});

test("variant and size are combined", () => {
  const cls = buttonClass("danger", "sm");
  expect(cls).toContain("text-rose-700");
  expect(cls).toContain("text-xs");
  expect(cls).not.toContain("px-3");
});

test("caller classes override the variant", () => {
  expect(buttonClass("primary", "md", "text-black")).toContain("text-black");
  expect(buttonClass("primary", "md", "text-black")).not.toContain("text-accent");
});

test("ghost buttons dim more when disabled", () => {
  const cls = buttonClass("ghost", "xs");
  expect(cls).toContain("disabled:opacity-30");
  expect(cls).not.toContain("disabled:opacity-40");
});
