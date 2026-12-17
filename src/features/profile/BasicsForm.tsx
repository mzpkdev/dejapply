import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState, type FormEvent } from "react";

import type { Basics } from "../../bindings/Basics.ts";
import { commands, keys } from "../../lib/commands.ts";
import { Button, toaster, ErrorMessage, TextField, TextAreaField } from "../../ui-toolkit/index.ts";
import { usePendingDraft } from "../shared/DraftGuard.tsx";
import { LinksEditor } from "../shared/LinksEditor.tsx";
import { PRIVATE_HINT } from "./shared.tsx";

/** Edits profile basics. `draft` stays null until the user types, so refreshed data shows through. */
export function BasicsForm({ basics }: { basics: Basics }) {
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState<Basics | null>(null);
  usePendingDraft(draft !== null);
  const value = draft ?? basics;
  const set = (patch: Partial<Basics>) => setDraft({ ...value, ...patch });

  const save = useMutation({
    mutationFn: () => commands.updateProfileBasics(value),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: keys.profile });
      setDraft((latest) => (latest === value ? null : latest));
      toaster.success({ title: "Profile saved." });
    },
  });

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    save.mutate();
  }

  return (
    <form
      id="basics"
      tabIndex={-1}
      onSubmit={onSubmit}
      className="flex flex-col gap-4 max-lg:scroll-mt-24"
    >
      <h2 className="font-serif text-xl font-semibold tracking-tight">Basics</h2>
      <div className="grid gap-4 sm:grid-cols-2">
        <TextField label="Name" value={value.name} onChange={(name) => set({ name })} />
        <TextField
          label="Headline"
          placeholder="Senior Backend Engineer"
          value={value.headline}
          onChange={(headline) => set({ headline })}
        />
        <TextField label="Email" value={value.email} onChange={(email) => set({ email })} />
        <TextField label="Phone" value={value.phone} onChange={(phone) => set({ phone })} />
        <TextField
          label="Location"
          value={value.location}
          onChange={(location) => set({ location })}
        />
      </div>
      <LinksEditor value={value.links} onChange={(links) => set({ links })} />
      <TextAreaField
        label="Summary"
        hint="printable"
        rows={3}
        value={value.summary}
        onChange={(summary) => set({ summary })}
      />
      <TextAreaField
        label="Footer note"
        hint="printable, e.g. a consent clause"
        rows={3}
        value={value.footerNote}
        onChange={(footerNote) => set({ footerNote })}
      />
      <TextAreaField
        label="Notes"
        hint={PRIVATE_HINT}
        tinted
        rows={3}
        value={value.notes}
        onChange={(notes) => set({ notes })}
      />
      <div className="flex items-center justify-between gap-2">
        <ErrorMessage role="alert" size="xs">
          {save.isError ? String(save.error) : null}
        </ErrorMessage>
        <div className="flex items-center gap-3">
          {draft && <span className="text-xs text-amber-700">Unsaved changes</span>}
          <Button type="submit" disabled={!draft || save.isPending} variant="primary">
            Save basics
          </Button>
        </div>
      </div>
    </form>
  );
}
