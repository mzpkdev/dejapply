import { skipToken, useQuery } from "@tanstack/react-query";
import { Link, createFileRoute } from "@tanstack/react-router";
import { useState } from "react";

import { ResumeBuilder } from "../features/resumes/index.ts";
import { commands, keys } from "../lib/commands.ts";
import { ErrorMessage, Icon } from "../ui-toolkit/index.ts";

type EditorSearch = { name?: string; template?: string };

export const Route = createFileRoute("/resumes/$id")({
  validateSearch: (search): EditorSearch => ({
    name: typeof search.name === "string" ? search.name : undefined,
    template: typeof search.template === "string" ? search.template : undefined,
  }),
  component: ResumePage,
});

function ResumePage() {
  const { id } = Route.useParams();
  const { name = "", template = "classic" } = Route.useSearch();
  const navigate = Route.useNavigate();
  const isNew = id === "new";
  const [createdId, setCreatedId] = useState<string>();
  const profile = useQuery({
    queryKey: [...keys.profile, "resume-content"],
    queryFn: commands.profileResumeContent,
    gcTime: 0,
  });
  const saved = useQuery({
    queryKey: isNew ? ["resumes", "new"] : keys.resume(Number(id)),
    queryFn: isNew ? skipToken : () => commands.getResume(Number(id)),
  });
  const source = isNew ? profile : saved;
  const resume = isNew ? profile.data && { name, template, content: profile.data } : saved.data;

  function openSaved(savedId: number) {
    // Keep this editor mounted, including focus and any changes typed during creation.
    setCreatedId(String(savedId));
    return navigate({
      to: "/resumes/$id",
      params: { id: String(savedId) },
      search: {},
      replace: true,
      resetScroll: false,
      ignoreBlocker: true,
    });
  }

  return (
    <main
      key={id === createdId ? "new" : id}
      className="page-width flex max-w-[110rem] flex-col gap-4 py-6"
    >
      <Link to="/resumes" className="text-sm text-zinc-500 hover:text-zinc-900">
        <Icon name="arrowLeft" /> All CVs
      </Link>
      {source.isPending && <p className="text-sm text-zinc-500">Loading…</p>}
      {source.isError && <ErrorMessage>{String(source.error)}</ErrorMessage>}
      {resume && <ResumeBuilder resume={resume} profile={profile.data} onCreated={openSaved} />}
    </main>
  );
}
