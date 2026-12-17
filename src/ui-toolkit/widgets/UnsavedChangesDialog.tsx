import { ConfirmDialog } from "../compounds/ConfirmDialog.tsx";

/** "Stay / Leave" prompt for navigating away from unsaved edits. */
export function UnsavedChangesDialog({
  open,
  description = "You have unsaved changes. Leave without saving?",
  discardDraft,
  onStay,
  onLeave,
}: {
  open: boolean;
  description?: string;
  discardDraft?: boolean;
  onStay: () => void;
  onLeave: () => void;
}) {
  return (
    <ConfirmDialog
      open={open}
      title="Unsaved changes"
      description={description}
      cancelLabel={discardDraft ? "Keep editing" : "Stay"}
      confirmLabel={discardDraft ? "Discard" : "Leave"}
      destructive
      onCancel={onStay}
      onConfirm={onLeave}
    />
  );
}
