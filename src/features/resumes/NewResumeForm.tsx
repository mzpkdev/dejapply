import { useNavigate } from "@tanstack/react-router";
import { useState, type FormEvent } from "react";

import { Button, TextField } from "../../ui-toolkit/index.ts";
import { TemplateSelect } from "./TemplateSelect.tsx";

export function NewResumeForm() {
  const navigate = useNavigate();
  const [name, setName] = useState("");
  const [template, setTemplate] = useState("");

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void navigate({
      to: "/resumes/$id",
      params: { id: "new" },
      search: { name: name.trim(), template: template || undefined },
    });
  }

  return (
    <form onSubmit={onSubmit} className="flex flex-col gap-2 border-y border-zinc-200 py-6">
      <div className="flex items-end gap-4">
        <TextField
          label="New CV name"
          className="flex-1"
          placeholder="Acme — Senior Rust Developer"
          value={name}
          onChange={setName}
          required
        />
        <TemplateSelect value={template} onChange={setTemplate} defaultOption className="w-40" />
        <Button type="submit" disabled={!name.trim()} variant="primary">
          Create from profile
        </Button>
      </div>
    </form>
  );
}
