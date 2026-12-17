import type { ReactNode } from "react";

import { cn } from "../cn.ts";

export function EmptyState({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <div className={cn("px-6 py-10 text-center text-sm text-zinc-500", className)}>{children}</div>
  );
}
