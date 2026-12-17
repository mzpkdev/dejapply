import { useState, type ReactNode } from "react";

import {
  Button,
  Icon,
  Collapsible,
  RowControls,
  Select,
  moveItem,
  removeAt,
  replaceAt,
} from "../../ui-toolkit/index.ts";

export type EditorProps<T> = {
  value: T;
  onChange: (patch: Partial<T>) => void;
  onTagPendingChange?: (pending: boolean) => void;
};

export function EntrySection<T>({
  title,
  items,
  onChange,
  onTagPendingChange,
  blank,
  label,
  Editor,
  fromProfile,
}: {
  title: string;
  items: T[];
  onChange: (update: (items: T[]) => T[]) => void;
  onTagPendingChange?: (pending: boolean) => void;
  blank: () => T;
  label: (item: T) => string;
  Editor: (props: EditorProps<T>) => ReactNode;
  fromProfile: T[];
}) {
  const [open, setOpen] = useState<number | null>(null);

  return (
    <section
      id={"resume-" + title}
      tabIndex={-1}
      aria-label={title}
      className="flex scroll-mt-24 flex-col gap-3 border-t border-zinc-200 pt-4"
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="text-sm font-semibold tracking-tight">
          {title} ({items.length})
        </h3>
        <div className="flex items-center gap-2">
          <Select
            label={`Add ${title.toLowerCase()} entry from profile`}
            hideLabel
            size="sm"
            className="w-44"
            placeholder="Add from profile…"
            value=""
            disabled={fromProfile.length === 0}
            options={fromProfile.map((item, i) => ({
              value: String(i),
              label: label(item) || "(untitled)",
            }))}
            onChange={(value) => {
              if (!value) return;
              const picked = fromProfile[Number(value)];
              if (picked === undefined) return;
              const copy = structuredClone(picked);
              onChange((latest) => [...latest, copy]);
              setOpen(items.length);
            }}
          />
          <Button
            variant="ghost"
            size="xs"
            onClick={() => {
              const item = blank();
              onChange((latest) => [...latest, item]);
              setOpen(items.length);
            }}
          >
            <Icon name="plus" /> Blank
          </Button>
        </div>
      </div>
      {items.length > 0 && (
        <ul className="divide-y divide-zinc-100 border-t border-zinc-200">
          {items.map((item, index) => (
            <Collapsible.Root
              key={index}
              open={open === index}
              onOpenChange={(details) => setOpen(details.open ? index : null)}
              lazyMount
              unmountOnExit
              asChild
            >
              <li className="px-3 py-2">
                <div className="flex items-center gap-3">
                  <span className="min-w-0 flex-1 truncate text-sm">
                    {label(item) || <span className="text-zinc-400">(untitled)</span>}
                  </span>
                  <RowControls
                    index={index}
                    count={items.length}
                    onMove={(to) => {
                      onChange((latest) => moveItem(latest, index, to));
                      if (open === index) setOpen(to);
                      else if (open === to) setOpen(index);
                    }}
                    onDelete={() => {
                      onChange((latest) => removeAt(latest, index));
                      setOpen(null);
                    }}
                    extra={
                      <Collapsible.Trigger asChild>
                        <Button variant="ghost" size="xs">
                          {open === index ? "Close" : "Edit"}
                        </Button>
                      </Collapsible.Trigger>
                    }
                  />
                </div>
                <Collapsible.Content className="mt-3">
                  <Editor
                    value={item}
                    onTagPendingChange={onTagPendingChange}
                    onChange={(patch) =>
                      onChange((latest) => {
                        const row = latest[index];
                        return row === undefined
                          ? latest
                          : replaceAt(latest, index, { ...row, ...patch });
                      })
                    }
                  />
                </Collapsible.Content>
              </li>
            </Collapsible.Root>
          ))}
        </ul>
      )}
    </section>
  );
}
