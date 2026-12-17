import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState, type FormEvent } from "react";

import type { Status } from "../../bindings/Status.ts";
import { commands, keys } from "../../lib/commands.ts";
import { isStatus, today } from "../../lib/format.ts";
import {
  Button,
  ErrorMessage,
  Input,
  Select,
  Textarea,
  toaster,
  Icon,
} from "../../ui-toolkit/index.ts";
import { usePendingDraft } from "../shared/DraftGuard.tsx";
import { statusOptions } from "./statusOptions.ts";

export function TimelineForm({ applicationId }: { applicationId: number }) {
  const queryClient = useQueryClient();
  const [status, setStatus] = useState<Status | "">("");
  const [note, setNote] = useState("");
  const [occurredOn, setOccurredOn] = useState(today);

  const add = useMutation({
    mutationFn: () =>
      commands.addTimelineEvent(applicationId, {
        status: status || undefined,
        note: note.trim() || undefined,
        occurredOn,
      }),
    onSuccess: (entry) => {
      if (entry.status === "offer" || entry.status === "interviewing") {
        toaster.success({
          title: (
            <span className="flex items-center gap-2">
              <Icon name="spark" className="size-5 text-emerald-700 motion-safe:animate-bounce" />
              {entry.status === "offer" ? "An offer! Congratulations." : "You landed an interview!"}
            </span>
          ),
          description:
            entry.status === "offer"
              ? "Take a moment to enjoy this one."
              : "Good luck with the conversation.",
          duration: 4500,
        });
      } else {
        toaster.success({ title: "Timeline updated." });
      }
      setStatus("");
      setNote("");
      setOccurredOn(today());
      return queryClient.invalidateQueries({ queryKey: keys.applications });
    },
  });

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    add.mutate();
  }

  const empty = !status && !note.trim();
  usePendingDraft(!empty);

  return (
    <form
      onSubmit={onSubmit}
      className="flex flex-col gap-2 rounded-lg border border-zinc-200 bg-zinc-50 p-3"
    >
      <div className="flex gap-2">
        <Select
          label="New status"
          hideLabel
          className="flex-1"
          value={status}
          onChange={(value) => setStatus(isStatus(value) ? value : "")}
          options={statusOptions}
          emptyLabel="Status unchanged"
        />
        <Input
          type="date"
          aria-label="Date"
          required
          value={occurredOn}
          onChange={(event) => setOccurredOn(event.target.value)}
          className="w-36 shrink-0 self-start"
        />
      </div>
      <Textarea
        aria-label="Note"
        placeholder="What happened? Add a note or next step."
        rows={2}
        value={note}
        onChange={(event) => setNote(event.target.value)}
      />
      <div className="flex items-center justify-end gap-2">
        <ErrorMessage size="xs">{add.isError ? String(add.error) : null}</ErrorMessage>
        <Button type="submit" variant="primary" disabled={empty || add.isPending}>
          Add to timeline
        </Button>
      </div>
    </form>
  );
}
