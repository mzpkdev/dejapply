import { useState, type ReactNode } from "react";

import { Button, type ButtonProps } from "../primitives/Button.tsx";
import { ConfirmDialog } from "./ConfirmDialog.tsx";

/** A button that asks for confirmation in an alert dialog before it calls `onConfirm`. */
export function ConfirmButton({
  children,
  title,
  description,
  confirmLabel,
  destructive = true,
  onConfirm,
  ...button
}: Omit<ButtonProps, "onClick" | "title"> & {
  children: ReactNode;
  /** The dialog's question, e.g. "Delete this resume?". */
  title: string;
  description?: string;
  confirmLabel?: string;
  destructive?: boolean;
  onConfirm: () => void;
}) {
  const [open, setOpen] = useState(false);

  return (
    <ConfirmDialog
      trigger={<Button {...button}>{children}</Button>}
      onOpen={() => setOpen(true)}
      open={open}
      title={title}
      description={description}
      confirmLabel={confirmLabel}
      destructive={destructive}
      onCancel={() => setOpen(false)}
      onConfirm={() => {
        setOpen(false);
        onConfirm();
      }}
    />
  );
}
