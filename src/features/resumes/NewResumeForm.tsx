import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { useState, type FormEvent } from "react";

import { commands, keys } from "../../lib/commands.ts";
import { Button, ErrorMessage, TextField } from "../../ui-toolkit/index.ts";
import { TemplateSelect } from "./TemplateSelect.tsx";

export function NewResumeForm() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const [name, setName] = useState("");
  const [template, setTemplate] = useState("");

  const create = useMutation({
    mutationFn: () => commands.createResume({ name: name.trim(), template: template || undefined }),
    onSuccess: async (resume) => {
      await queryClient.invalidateQueries({ queryKey: keys.resumes });
      await navigate({ to: "/resumes/$id", params: { id: String(resume.id) } });
    },
  });

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    create.mutate();
  }

  return (
    <form onSubmit={onSubmit} className="flex flex-col gap-2 border-y border-zinc-200 py-6">
      <div className="flex items-end gap-4">
        <TextField
          label="New resume name"
          className="flex-1"
          placeholder="Acme — Senior Rust Developer"
          value={name}
          onChange={setName}
          required
        />
        <TemplateSelect value={template} onChange={setTemplate} defaultOption className="w-40" />
        <Button type="submit" disabled={!name.trim() || create.isPending} variant="primary">
          Create from profile
        </Button>
      </div>
      {create.isError && <ErrorMessage size="xs">{String(create.error)}</ErrorMessage>}
    </form>
  );
}
