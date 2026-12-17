import { useBlocker } from "@tanstack/react-router";
import { createContext, useContext, useEffect, useState, type ReactNode } from "react";

import { UnsavedChangesDialog } from "../../ui-toolkit/index.ts";

// Several independent forms can be dirty at once. One route-level blocker handles them all.
const DraftCount = createContext<React.Dispatch<React.SetStateAction<number>> | null>(null);

export function usePendingDraft(dirty: boolean) {
  const update = useContext(DraftCount);
  useEffect(() => {
    if (!dirty || !update) return undefined;
    update((count) => count + 1);
    return () => update((count) => count - 1);
  }, [dirty, update]);
}

export function DraftGuard({ children }: { children: ReactNode }) {
  const [count, update] = useState(0);
  const blocker = useBlocker({
    shouldBlockFn: () => count > 0,
    enableBeforeUnload: count > 0,
    withResolver: true,
  });
  return (
    <DraftCount.Provider value={update}>
      {children}
      {blocker.status === "blocked" && (
        <UnsavedChangesDialog open onStay={blocker.reset} onLeave={blocker.proceed} />
      )}
    </DraftCount.Provider>
  );
}
