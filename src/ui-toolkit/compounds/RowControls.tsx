import type { ReactNode } from "react";

import { Button } from "../primitives/Button.tsx";
import { Icon } from "../primitives/Icon.tsx";
import { ConfirmButton } from "./ConfirmButton.tsx";

/** Up / down / delete for a row in a list. */
export function RowControls({
  index,
  count,
  onMove,
  onDelete,
  disabled,
  extra,
  noun,
  confirmDelete = true,
  deleteTitle = "Delete this item?",
  className,
}: {
  index: number;
  count: number;
  onMove?: (to: number) => void;
  onDelete: () => void;
  disabled?: boolean;
  /** Extra buttons before the arrows. */
  extra?: ReactNode;
  /** Names the row in button labels: "Move bullet 2 up". Without it the labels are generic. */
  noun?: string;
  /** Delete asks first and shows "Delete"; otherwise it is an icon button. */
  confirmDelete?: boolean;
  deleteTitle?: string;
  className?: string;
}) {
  const named = (action: string) => (noun ? `${action} ${noun} ${index + 1}` : action);

  return (
    <span className={className ?? "flex items-center gap-2"}>
      {extra}
      {onMove && (
        <>
          <Button
            variant="ghost"
            size="xs"
            aria-label={noun ? `Move ${noun} ${index + 1} up` : "Move up"}
            title="Move up"
            disabled={disabled || index === 0}
            onClick={() => onMove(index - 1)}
          >
            <Icon name="arrowUp" />
          </Button>
          <Button
            variant="ghost"
            size="xs"
            aria-label={noun ? `Move ${noun} ${index + 1} down` : "Move down"}
            title="Move down"
            disabled={disabled || index === count - 1}
            onClick={() => onMove(index + 1)}
          >
            <Icon name="arrowDown" />
          </Button>
        </>
      )}
      {confirmDelete ? (
        <ConfirmButton
          variant="ghost"
          size="xs"
          disabled={disabled}
          title={deleteTitle}
          confirmLabel="Delete"
          onConfirm={onDelete}
        >
          Delete
        </ConfirmButton>
      ) : (
        <Button
          variant="ghost"
          size="xs"
          aria-label={named("Remove")}
          disabled={disabled}
          onClick={onDelete}
        >
          <Icon name="close" />
        </Button>
      )}
    </span>
  );
}
