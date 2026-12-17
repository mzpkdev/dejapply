import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, createFileRoute } from "@tanstack/react-router";
import { useState } from "react";

import { NewResumeForm } from "../features/resumes/index.ts";
import { commands, keys } from "../lib/commands.ts";
import { formatTimestamp } from "../lib/format.ts";
import {
  ConfirmButton,
  ErrorMessage,
  EmptyState,
  PageHeader,
  Icon,
  Input,
} from "../ui-toolkit/index.ts";

export const Route = createFileRoute("/resumes/")({
  component: ResumesPage,
});

function ResumesPage() {
  const resumes = useQuery({ queryKey: keys.resumes, queryFn: commands.listResumes });
  const queryClient = useQueryClient();

  const remove = useMutation({
    mutationFn: (id: number) => commands.deleteResume(id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: keys.resumes }),
  });

  const [filter, setFilter] = useState("");
  const visible = resumes.data?.filter((resume) =>
    resume.name.toLowerCase().includes(filter.trim().toLowerCase()),
  );
  return (
    <main className="mx-auto flex max-w-6xl flex-col gap-6 px-6 py-6">
      <PageHeader
        title="Resumes"
        description="Start with your profile, then bring the most relevant parts of your story forward for each role."
      />

      <NewResumeForm />

      {resumes.isError && <ErrorMessage size="sm">{String(resumes.error)}</ErrorMessage>}
      {remove.isError && <ErrorMessage size="sm">{String(remove.error)}</ErrorMessage>}
      {resumes.isPending && <output className="text-sm text-zinc-500">Loading resumes…</output>}
      {resumes.data?.length === 0 && (
        <EmptyState className="bg-surface">
          <Icon name="file" className="mx-auto mb-2 size-7 text-accent" />
          <h2 className="mb-1 font-serif text-xl font-semibold text-zinc-900">
            Your first resume starts here
          </h2>
          Give it a name above. You can edit the copy freely without changing your{" "}
          <Link to="/profile" className="text-accent underline">
            profile
          </Link>
          .
        </EmptyState>
      )}
      {resumes.data && resumes.data.length > 0 && (
        <>
          <div className="flex items-center justify-between gap-5">
            <h2 className="font-serif text-xl font-semibold tracking-tight">Your library</h2>
            <Input
              type="search"
              aria-label="Filter resumes"
              className="max-w-64"
              placeholder="Find a resume by name…"
              value={filter}
              onChange={(event) => setFilter(event.target.value)}
            />
          </div>
          {visible?.length === 0 && <EmptyState>No resumes match that name.</EmptyState>}
          <ul className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            {visible?.map((resume) => (
              <li
                key={resume.id}
                className="relative flex flex-col gap-4 panel p-5 hover:border-accent"
              >
                <div className="flex items-center justify-between gap-3">
                  <span className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-zinc-100 text-accent">
                    <Icon name="file" className="size-5" />
                  </span>
                  <span className="text-xs font-medium text-zinc-500">{resume.template}</span>
                </div>
                <Link
                  to="/resumes/$id"
                  params={{ id: String(resume.id) }}
                  className="flex-1 font-semibold after:absolute after:inset-0 hover:text-accent"
                >
                  {resume.name}
                </Link>
                <div className="flex items-center justify-between gap-2 border-t border-zinc-100 pt-3 text-xs text-zinc-500">
                  Updated {formatTimestamp(resume.updatedAt)}
                  <ConfirmButton
                    className="relative hover:text-rose-700"
                    variant="ghost"
                    size="sm"
                    title={`Delete “${resume.name}”?`}
                    confirmLabel="Delete"
                    disabled={remove.isPending}
                    onConfirm={() => remove.mutate(resume.id)}
                  >
                    Delete
                  </ConfirmButton>
                </div>
              </li>
            ))}
          </ul>
        </>
      )}
    </main>
  );
}
