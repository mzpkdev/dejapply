import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { ManualPosition } from "../../bindings/ManualPosition.ts";
import { commands } from "../../lib/commands.ts";
import { workModeLabels } from "../../lib/format.ts";
import {
  Button,
  Dialog,
  ErrorMessage,
  Field,
  Icon,
  Input,
  Portal,
  toaster,
} from "../../ui-toolkit/index.ts";

function list(value: string) {
  return value
    .split(",")
    .map((part) => part.trim())
    .filter(Boolean);
}

export function AddPosition({ onSaved }: { onSaved: () => void }) {
  const [open, setOpen] = useState(false);
  const client = useQueryClient();
  const save = useMutation({
    networkMode: "always",
    mutationFn: (position: ManualPosition) => commands.addPosition(position),
    onSuccess: (_, position) => {
      void client.invalidateQueries({ queryKey: ["positions"] });
      setOpen(false);
      onSaved();
      toaster.success({
        title: "Position saved",
        description: `${position.title} · ${position.company}`,
      });
    },
  });
  return (
    <Dialog.Root
      open={open}
      onOpenChange={({ open: nextOpen }) => {
        if (save.isPending) return;
        save.reset();
        setOpen(nextOpen);
      }}
      closeOnInteractOutside={false}
      lazyMount
      unmountOnExit
    >
      <Dialog.Trigger asChild>
        <Button size="xs" variant="primary" className="text-sm">
          <Icon name="plus" className="mr-1" /> Add position
        </Button>
      </Dialog.Trigger>
      <Portal>
        <Dialog.Backdrop className="fixed inset-0 z-40 bg-zinc-900/20" />
        <Dialog.Positioner className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <Dialog.Content className="max-h-full w-full max-w-lg scroll-pane border border-zinc-200 bg-surface p-6">
            <Dialog.Title className="font-serif text-2xl font-semibold">Add position</Dialog.Title>
            <Dialog.Description className="mt-1 mb-5 text-sm text-zinc-600">
              Save a job from any site without recording an application.
            </Dialog.Description>
            <form
              onSubmit={(event) => {
                event.preventDefault();
                if (save.isPending) return;
                const form = new FormData(event.currentTarget);
                const field = (key: string) => {
                  const value = form.get(key);
                  return typeof value === "string" ? value.trim() : "";
                };
                const mode = field("workMode");
                save.mutate({
                  url: field("url"),
                  title: field("title"),
                  company: field("company"),
                  cities: list(field("cities")),
                  skills: list(field("skills")),
                  seniority: list(field("seniority")),
                  workMode:
                    mode === "remote" || mode === "hybrid" || mode === "onsite" ? mode : null,
                });
              }}
            >
              <fieldset disabled={save.isPending} className="grid grid-cols-2 gap-4">
                <legend className="sr-only">Position details</legend>
                <Field label="Posting URL" required className="col-span-2">
                  <Input name="url" type="url" required placeholder="https://…" />
                </Field>
                <Field label="Job title" required>
                  <Input name="title" required pattern=".*\S.*" />
                </Field>
                <Field label="Company" required>
                  <Input name="company" required pattern=".*\S.*" />
                </Field>
                <p className="col-span-2 mt-1 border-t border-zinc-200 pt-4 text-xs font-semibold text-zinc-500">
                  Optional details
                </p>
                <Field label="Cities" hint="(comma-separated)">
                  <Input name="cities" placeholder="Warsaw, Kraków" />
                </Field>
                <label className="flex flex-col gap-1 text-xs font-medium text-zinc-600">
                  Work mode
                  <select name="workMode" className="w-full field-line bg-surface py-2 text-sm">
                    <option value="">Unspecified</option>
                    {Object.entries(workModeLabels).map(([value, label]) => (
                      <option key={value} value={value}>
                        {label}
                      </option>
                    ))}
                  </select>
                </label>
                <Field label="Seniority">
                  <Input name="seniority" placeholder="Senior" />
                </Field>
                <Field label="Skills" hint="(comma-separated)">
                  <Input name="skills" placeholder="React, TypeScript" />
                </Field>
              </fieldset>
              {save.error && (
                <ErrorMessage role="alert" className="mt-3">
                  {String(save.error)}
                </ErrorMessage>
              )}
              <div className="mt-6 flex justify-end gap-2">
                <Dialog.CloseTrigger asChild>
                  <Button disabled={save.isPending}>Cancel</Button>
                </Dialog.CloseTrigger>
                <Button type="submit" variant="primary" disabled={save.isPending}>
                  {save.isPending ? "Saving…" : "Save position"}
                </Button>
              </div>
            </form>
          </Dialog.Content>
        </Dialog.Positioner>
      </Portal>
    </Dialog.Root>
  );
}
