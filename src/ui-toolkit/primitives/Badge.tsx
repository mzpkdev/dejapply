import type { ComponentProps } from "react";

import { cn } from "../cn.ts";

/** An inline label. Pass colors through `className`. */
export function Badge({ className, ...props }: ComponentProps<"span">) {
  return (
    <span
      className={cn("inline-flex items-center text-sm font-medium whitespace-nowrap", className)}
      {...props}
    />
  );
}
