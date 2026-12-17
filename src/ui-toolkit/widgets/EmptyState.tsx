import type { ReactNode } from "react";

import { cn } from "../cn.ts";

export function EmptyState({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <div
      className={cn(
        "rounded-lg border border-dashed border-zinc-300 px-6 py-10 text-center text-sm text-zinc-500",
        className,
      )}
    >
      {children}
    </div>
  );
}
