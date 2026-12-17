import type { ReactNode } from "react";

import { moveItem, removeAt, replaceAt } from "../list.ts";
import { Button } from "../primitives/Button.tsx";
import { Icon } from "../primitives/Icon.tsx";
import { RowControls } from "./RowControls.tsx";

/**
 * A fieldset editing a list: one row per item, optional reordering, remove, and an add button.
 * `renderRow` draws the fields of one item; `update` replaces that item.
 */
export function SortableListEditor<T>({
  legend,
  items,
  onChange,
  blank,
  addLabel,
  noun,
  renderRow,
  movable = true,
  rowClassName = "flex gap-2",
  controlsClassName = "flex shrink-0 items-center gap-2 pt-5",
}: {
  legend: string;
  items: T[];
  onChange: (items: T[]) => void;
  blank: () => T;
  addLabel: string;
  /** Names a row in its button labels, e.g. "bullet" gives "Move bullet 1 up". */
  noun: string;
  renderRow: (item: T, index: number, update: (next: T) => void) => ReactNode;
  movable?: boolean;
  rowClassName?: string;
  controlsClassName?: string;
}) {
  return (
    <fieldset className="flex flex-col gap-2">
      <legend className="text-xs font-medium text-zinc-600">{legend}</legend>
      {items.map((item, index) => (
        <div key={index} className={rowClassName}>
          {renderRow(item, index, (next) => onChange(replaceAt(items, index, next)))}
          <RowControls
            index={index}
            count={items.length}
            noun={noun}
            confirmDelete={false}
            className={controlsClassName}
            onMove={movable ? (to) => onChange(moveItem(items, index, to)) : undefined}
            onDelete={() => onChange(removeAt(items, index))}
          />
        </div>
      ))}
      <Button
        variant="ghost"
        size="xs"
        className="self-start"
        onClick={() => onChange([...items, blank()])}
      >
        <Icon name="plus" /> {addLabel}
      </Button>
    </fieldset>
  );
}
