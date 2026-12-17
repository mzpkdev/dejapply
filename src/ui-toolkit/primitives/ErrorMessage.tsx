import type { ComponentProps } from "react";

import { cn } from "../cn.ts";

export function ErrorMessage({
  size = "sm",
  className,
  ...props
}: ComponentProps<"p"> & { size?: "sm" | "xs" }) {
  return (
    <p
      className={cn("text-red-600", size === "sm" ? "text-sm" : "text-xs", className)}
      {...props}
    />
  );
}
