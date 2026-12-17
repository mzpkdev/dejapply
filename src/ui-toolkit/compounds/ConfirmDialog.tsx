import { Dialog } from "@ark-ui/react/dialog";
import { Portal } from "@ark-ui/react/portal";
import type { ReactElement } from "react";

import { Button } from "../primitives/Button.tsx";

/**
 * A modal that asks for confirmation. Uses `role="alertdialog"`, so Ark focuses the cancel
 * button first and only closes on Escape or the buttons, never on an outside click.
 */
export function ConfirmDialog({
  open,
  trigger,
  onOpen,
  title,
  description,
  confirmLabel = "Confirm",
  cancelLabel = "Cancel",
  destructive,
  onConfirm,
  onCancel,
}: {
  open: boolean;
  trigger?: ReactElement;
  onOpen?: () => void;
  title: string;
  description?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  /** Styles the confirm button as a destructive action. */
  destructive?: boolean;
  onConfirm: () => void;
  /** Called on the cancel button and on Escape. */
  onCancel: () => void;
}) {
  return (
    <Dialog.Root
      role="alertdialog"
      open={open}
      onOpenChange={(details) => {
        if (details.open) onOpen?.();
        else onCancel();
      }}
      lazyMount
      unmountOnExit
    >
      {trigger && <Dialog.Trigger asChild>{trigger}</Dialog.Trigger>}
      <Portal>
        <Dialog.Backdrop className="fixed inset-0 z-40 bg-black/45" />
        <Dialog.Positioner className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <Dialog.Content className="flex w-full max-w-sm flex-col gap-3 rounded-lg border border-zinc-200 bg-surface p-4 shadow-lg">
            <Dialog.Title className="text-sm font-semibold tracking-tight">{title}</Dialog.Title>
            {description && (
              <Dialog.Description className="text-sm text-zinc-600">
                {description}
              </Dialog.Description>
            )}
            <div className="flex justify-end gap-2">
              <Dialog.CloseTrigger asChild>
                <Button variant="secondary">{cancelLabel}</Button>
              </Dialog.CloseTrigger>
              <Button variant={destructive ? "danger" : "primary"} onClick={onConfirm}>
                {confirmLabel}
              </Button>
            </div>
          </Dialog.Content>
        </Dialog.Positioner>
      </Portal>
    </Dialog.Root>
  );
}
