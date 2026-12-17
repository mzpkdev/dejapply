import { ConfirmDialog } from "../compounds/ConfirmDialog.tsx";

/** "Stay / Leave" prompt for navigating away from unsaved edits. */
export function UnsavedChangesDialog({
  open,
  description = "You have unsaved changes. Leave without saving?",
  onStay,
  onLeave,
}: {
  open: boolean;
  description?: string;
  onStay: () => void;
  onLeave: () => void;
}) {
  return (
    <ConfirmDialog
      open={open}
      title="Unsaved changes"
      description={description}
      cancelLabel="Stay"
      confirmLabel="Leave"
      destructive
      onCancel={onStay}
      onConfirm={onLeave}
    />
  );
}
