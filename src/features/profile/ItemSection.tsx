import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState, useRef, useEffect, type FormEvent, type ReactNode } from "react";

import type { ProfileItem } from "../../bindings/ProfileItem.ts";
import type { ProfileSection } from "../../bindings/ProfileSection.ts";
import { commands, keys } from "../../lib/commands.ts";
import { Button, ErrorMessage, RowControls } from "../../ui-toolkit/index.ts";
import { usePendingDraft } from "../shared/DraftGuard.tsx";
import type { EditorProps } from "./shared.tsx";

/**
 * A profile section with inline editing, addition, deletion and reordering.
 * New items have id 0 until the server assigns one.
 */
export function ItemSection<T extends { id: number }>({
  title,
  section,
  items,
  blank,
  toItem,
  View,
  Editor,
}: {
  title: string;
  section: ProfileSection;
  items: T[];
  blank: () => T;
  toItem: (value: T) => ProfileItem;
  View: (props: { item: T }) => ReactNode;
  Editor: (props: EditorProps<T>) => ReactNode;
}) {
  const queryClient = useQueryClient();
  const [editing, setEditing] = useState<number | null>(null);
  const refresh = () => queryClient.invalidateQueries({ queryKey: keys.profile });

  const move = useMutation({
    mutationFn: ({ id, to }: { id: number; to: number }) =>
      commands.moveProfileItem(section, id, to),
    onSuccess: refresh,
  });
  const remove = useMutation({
    mutationFn: (id: number) => commands.deleteProfileItem(section, id),
    onSuccess: refresh,
  });

  const heading = `${title} (${items.length})`;

  return (
    <section
      tabIndex={-1}
      id={section}
      aria-label={title}
      className="flex flex-col gap-3 max-lg:scroll-mt-24"
    >
      <div className="flex items-center justify-between">
        <h2 className="font-serif text-xl font-semibold tracking-tight">{heading}</h2>
        <Button disabled={editing !== null} onClick={() => setEditing(0)} variant="secondary">
          Add
        </Button>
      </div>
      {(move.isError || remove.isError) && (
        <ErrorMessage size="xs">{String(move.error ?? remove.error)}</ErrorMessage>
      )}
      <ul className="divide-y divide-zinc-100 border-t border-zinc-200">
        {items.length === 0 && editing !== 0 && (
          <li className="py-3 text-sm text-zinc-400">Add an entry when you’re ready.</li>
        )}
        {items.map((item, index) =>
          editing === item.id ? (
            <li key={item.id} className="p-3">
              <ItemForm
                initial={item}
                toItem={toItem}
                Editor={Editor}
                onDone={() => setEditing(null)}
              />
            </li>
          ) : (
            <li
              key={item.id}
              className="flex items-start gap-3 px-3 py-3 focus-within:bg-zinc-100 hover:bg-zinc-100"
            >
              <div className="min-w-0 flex-1 text-sm">
                <View item={item} />
              </div>
              <div className="flex shrink-0 items-center gap-3">
                <Button
                  disabled={editing !== null}
                  onClick={() => setEditing(item.id)}
                  variant="ghost"
                  size="xs"
                >
                  Edit
                </Button>
                <RowControls
                  index={index}
                  count={items.length}
                  disabled={move.isPending || remove.isPending}
                  onMove={(to) => move.mutate({ id: item.id, to })}
                  onDelete={() => remove.mutate(item.id)}
                />
              </div>
            </li>
          ),
        )}
        {editing === 0 && (
          <li className="p-3">
            <ItemForm
              initial={blank()}
              toItem={toItem}
              Editor={Editor}
              onDone={() => setEditing(null)}
            />
          </li>
        )}
      </ul>
    </section>
  );
}

function ItemForm<T extends { id: number }>({
  initial,
  toItem,
  Editor,
  onDone,
}: {
  initial: T;
  toItem: (value: T) => ProfileItem;
  Editor: (props: EditorProps<T>) => ReactNode;
  onDone: () => void;
}) {
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState(initial);
  const [original] = useState(initial);
  usePendingDraft(draft !== original);
  const form = useRef<HTMLFormElement>(null);
  useEffect(() => {
    form.current?.scrollIntoView({ block: "start" });
    form.current?.querySelector("input")?.focus({ preventScroll: true });
  }, []);
  const save = useMutation({
    mutationFn: () => commands.saveProfileItem(toItem(draft)),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: keys.profile });
      onDone();
    },
  });

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    save.mutate();
  }

  return (
    <form ref={form} onSubmit={onSubmit} className="flex flex-col gap-3 max-lg:scroll-mt-14">
      <Editor value={draft} onChange={setDraft} />
      <div className="flex items-center justify-between gap-2">
        <ErrorMessage role="alert" size="xs">
          {save.isError ? String(save.error) : null}
        </ErrorMessage>
        <div className="flex gap-2">
          <Button onClick={onDone} variant="secondary">
            Cancel
          </Button>
          <Button type="submit" disabled={save.isPending} variant="primary">
            Save
          </Button>
        </div>
      </div>
    </form>
  );
}
