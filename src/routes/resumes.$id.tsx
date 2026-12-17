import { useQuery } from "@tanstack/react-query";
import { Link, createFileRoute } from "@tanstack/react-router";

import { ResumeBuilder } from "../features/resumes/index.ts";
import { commands, keys } from "../lib/commands.ts";
import { ErrorMessage, Icon } from "../ui-toolkit/index.ts";

export const Route = createFileRoute("/resumes/$id")({
  component: ResumePage,
});

function ResumePage() {
  const id = Number(Route.useParams().id);
  const resume = useQuery({ queryKey: keys.resume(id), queryFn: () => commands.getResume(id) });

  return (
    <main key={id} className="page-width flex max-w-[110rem] flex-col gap-4 py-6">
      <Link to="/resumes" className="text-sm text-zinc-500 hover:text-zinc-900">
        <Icon name="arrowLeft" /> All CVs
      </Link>
      {resume.isPending && <p className="text-sm text-zinc-500">Loading…</p>}
      {resume.isError && <ErrorMessage>{String(resume.error)}</ErrorMessage>}
      {resume.data && <ResumeBuilder resume={resume.data} />}
    </main>
  );
}
