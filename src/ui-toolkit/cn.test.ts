import { expect, test } from "vitest";

import { cn } from "./cn.ts";

test("later tailwind classes win conflicts", () => {
  const hidden = false;
  expect(cn("px-2 py-1", hidden && "hidden", "px-4")).toBe("py-1 px-4");
});
