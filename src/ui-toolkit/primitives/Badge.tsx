import type { ComponentProps } from "react";

import { cn } from "../cn.ts";

/** A small pill. Pass colors through `className`. */
export function Badge({ className, ...props }: ComponentProps<"span">) {
  return (
    <span
      className={cn(
        "inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium whitespace-nowrap ring-1 ring-inset",
        className,
      )}
      {...props}
    />
  );
}
