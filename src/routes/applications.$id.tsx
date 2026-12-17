import { useQuery } from "@tanstack/react-query";
import { Link, createFileRoute } from "@tanstack/react-router";

import { ApplicationDetails } from "../features/applications/index.ts";
import { DraftGuard } from "../features/shared/DraftGuard.tsx";
import { commands, keys } from "../lib/commands.ts";
import { ErrorMessage, Icon } from "../ui-toolkit/index.ts";

export const Route = createFileRoute("/applications/$id")({
  component: ApplicationPage,
});

function ApplicationPage() {
  const id = Number(Route.useParams().id);
  const application = useQuery({
    queryKey: keys.application(id),
    queryFn: () => commands.getApplication(id),
  });

  return (
    <main key={id} className="page-width flex flex-col gap-6 py-6">
      <Link to="/" className="text-sm text-zinc-500 hover:text-zinc-900">
        <Icon name="arrowLeft" /> All applications
      </Link>
      {application.isPending && <p className="text-sm text-zinc-500">Loading…</p>}
      {application.isError && <ErrorMessage size="sm">{String(application.error)}</ErrorMessage>}
      {application.data && (
        <DraftGuard>
          <ApplicationDetails app={application.data} />
        </DraftGuard>
      )}
    </main>
  );
}
