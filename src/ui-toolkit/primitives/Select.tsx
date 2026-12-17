import { Portal } from "@ark-ui/react/portal";
import { Select as ArkSelect, createListCollection } from "@ark-ui/react/select";
import { useMemo } from "react";

import { cn } from "../cn.ts";

export type SelectOption = { value: string; label: string };

/** Ark items need a non-empty value, so "no selection" is mapped to this one. */
const EMPTY = "__empty__";

/** A dropdown for one of `options`. `emptyLabel` adds a first entry that selects `""`. */
export function Select({
  label,
  hideLabel,
  value,
  onChange,
  options,
  emptyLabel,
  placeholder,
  size = "md",
  disabled,
  className,
}: {
  label: string;
  hideLabel?: boolean;
  value: string;
  onChange: (value: string) => void;
  options: readonly SelectOption[];
  emptyLabel?: string;
  placeholder?: string;
  size?: "md" | "sm";
  disabled?: boolean;
  className?: string;
}) {
  const collection = useMemo(() => {
    const items = [...options];
    if (emptyLabel !== undefined) items.unshift({ value: EMPTY, label: emptyLabel });
    return createListCollection({ items });
  }, [options, emptyLabel]);

  const selected = value === "" && emptyLabel !== undefined ? EMPTY : value;

  return (
    <ArkSelect.Root
      collection={collection}
      value={selected === "" ? [] : [selected]}
      onValueChange={({ value: [next] }) =>
        onChange(next === undefined || next === EMPTY ? "" : next)
      }
      disabled={disabled}
      lazyMount
      unmountOnExit
      className={cn("flex min-w-0 flex-col gap-1", className)}
    >
      <ArkSelect.Label className={cn("text-xs font-medium text-zinc-600", hideLabel && "sr-only")}>
        {label}
      </ArkSelect.Label>
      <ArkSelect.Control>
        <ArkSelect.Trigger
          className={cn(
            "flex w-full items-center justify-between gap-2 rounded-md border border-zinc-300 bg-surface px-2.5 text-left shadow-xs focus:border-accent focus:ring-2 focus:ring-accent/15 focus:outline-none data-disabled:opacity-40 data-[state=open]:border-zinc-500",
            size === "sm" ? "py-1 text-xs" : "py-1.5 text-sm",
          )}
        >
          <ArkSelect.ValueText placeholder={placeholder} className="truncate" />
          <ArkSelect.Indicator className="text-zinc-400" aria-hidden>
            ▾
          </ArkSelect.Indicator>
        </ArkSelect.Trigger>
      </ArkSelect.Control>
      <Portal>
        <ArkSelect.Positioner className="z-20">
          <ArkSelect.Content className="z-20 max-h-72 max-w-sm overflow-auto rounded-md border border-zinc-200 bg-surface p-1 text-sm break-words shadow-md focus:outline-none">
            {collection.items.map((item) => (
              <ArkSelect.Item
                key={item.value}
                item={item}
                className="flex cursor-pointer items-center justify-between gap-3 rounded px-2 py-1 data-disabled:opacity-40 data-highlighted:bg-zinc-100 data-[state=checked]:font-medium"
              >
                <ArkSelect.ItemText>{item.label}</ArkSelect.ItemText>
                <ArkSelect.ItemIndicator aria-hidden>✓</ArkSelect.ItemIndicator>
              </ArkSelect.Item>
            ))}
          </ArkSelect.Content>
        </ArkSelect.Positioner>
      </Portal>
      <ArkSelect.HiddenSelect />
    </ArkSelect.Root>
  );
}
