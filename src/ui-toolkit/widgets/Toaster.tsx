import { Portal } from "@ark-ui/react/portal";
import { Toast, Toaster as ArkToaster, createToaster } from "@ark-ui/react/toast";

import { Icon } from "../primitives/Icon.tsx";

/** Call `toaster.success({ title, description })` or `toaster.error(...)` from anywhere. */
export const toaster = createToaster({ placement: "bottom-end", overlap: true, gap: 12 });

/** Renders the toasts. Mount it once, near the root of the app. */
export function ToastHost() {
  return (
    <Portal>
      <ArkToaster toaster={toaster}>
        {(toast) => (
          <Toast.Root
            key={toast.id}
            className="z-(--z-index) flex h-(--height) w-80 max-w-[calc(100vw-2rem)] [translate:var(--x)_var(--y)] [scale:var(--scale)] items-start gap-3 border border-zinc-200 bg-surface p-3 text-sm opacity-(--opacity) will-change-[translate,opacity,scale] data-[type=error]:border-rose-300 data-[type=error]:bg-rose-50 data-[type=success]:border-emerald-300 data-[type=success]:bg-emerald-50 motion-safe:transition-[translate,scale,opacity,height] motion-safe:duration-300 motion-safe:data-[state=closed]:duration-200"
          >
            <div className="min-w-0 flex-1">
              <Toast.Title className="font-medium">{toast.title}</Toast.Title>
              <Toast.Description className="break-words text-zinc-600">
                {toast.description}
              </Toast.Description>
            </div>
            <Toast.CloseTrigger
              aria-label="Dismiss"
              className="text-xs text-zinc-500 hover:text-zinc-900"
            >
              <Icon name="close" />
            </Toast.CloseTrigger>
          </Toast.Root>
        )}
      </ArkToaster>
    </Portal>
  );
}
