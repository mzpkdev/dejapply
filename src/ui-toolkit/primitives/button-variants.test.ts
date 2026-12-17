import { expect, test } from "vitest";

import { buttonClass } from "./button-variants.ts";

test("defaults to a medium secondary button", () => {
  const cls = buttonClass();
  expect(cls).toContain("border-zinc-300");
  expect(cls).toContain("px-3");
});

test("variant and size are combined", () => {
  const cls = buttonClass("danger", "sm");
  expect(cls).toContain("bg-rose-600");
  expect(cls).toContain("text-xs");
  expect(cls).not.toContain("px-3");
});

test("caller classes override the variant", () => {
  expect(buttonClass("primary", "md", "bg-black")).toContain("bg-black");
  expect(buttonClass("primary", "md", "bg-black")).not.toContain("bg-action");
});

test("ghost buttons dim more when disabled", () => {
  const cls = buttonClass("ghost", "xs");
  expect(cls).toContain("disabled:opacity-30");
  expect(cls).not.toContain("disabled:opacity-40");
});
