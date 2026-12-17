import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { Link, createFileRoute, useNavigate } from "@tanstack/react-router";

import type { Status } from "../bindings/Status.ts";
import {
  Journal,
  StatusBadge,
  activity,
  navigateResults,
  searchLimit,
  statusOptions,
} from "../features/applications/index.ts";
import { commands, keys } from "../lib/commands.ts";
import { employer, formatDate, isStatus, today, workModeLabels } from "../lib/format.ts";
import { Button, ChipGroup, EmptyState, ErrorMessage, Icon, Input } from "../ui-toolkit/index.ts";

type ListSearch = { q?: string; status?: Status };

export const Route = createFileRoute("/")({
  validateSearch: (search: Record<string, unknown>): ListSearch => ({
    q: typeof search.q === "string" && search.q.trim() ? search.q : undefined,
    status: isStatus(search.status) ? search.status : undefined,
  }),
  component: ApplicationList,
});

function ApplicationList() {
  const { q, status } = Route.useSearch();
  const navigate = useNavigate({ from: Route.fullPath });
  const setSearch = (next: ListSearch) =>
    navigate({ search: (prev) => ({ ...prev, ...next }), replace: true, resetScroll: false });

  const base = { text: q, limit: searchLimit };
  const query = { ...base, status };
  const applications = useQuery({
    queryKey: keys.search(query),
    queryFn: () => commands.searchApplications(query),
    placeholderData: keepPreviousData,
  });
  const matches = useQuery({
    queryKey: keys.search(base),
    queryFn: () => commands.searchApplications(base),
  });
  const counts =
    matches.data && matches.data.length < searchLimit
      ? activity(matches.data, today()).counts
      : undefined;
  const filtered = Boolean(q || status);
  const rows = applications.data;

  return (
    <main className="mx-auto flex max-w-6xl flex-col gap-6 px-6 py-6 [@media(max-height:600px)]:gap-3 [@media(max-height:600px)]:py-3">
      <Journal />
      <section className="flex flex-col gap-4" aria-label="Applications" data-results>
        <div className="flex items-center justify-between gap-5">
          <h2 className="font-serif text-2xl font-semibold tracking-tight">Applications</h2>
          <div className="relative w-1/2 max-w-md">
            <Icon
              name="search"
              className="pointer-events-none absolute top-3 left-3 size-4 text-zinc-500"
            />
            <Input
              onKeyDown={navigateResults}
              aria-label="Search applications"
              type="search"
              // oxlint-disable-next-line jsx-a11y/no-autofocus
              autoFocus
              placeholder="Search company, role or posting…"
              value={q ?? ""}
              onChange={(event) => setSearch({ q: event.target.value || undefined })}
              className="h-10 rounded-xl pl-9"
            />
          </div>
        </div>
        <ChipGroup
          label="Filter by status"
          options={[
            { value: "all", label: "All", count: counts ? matches.data?.length : undefined },
            ...statusOptions.map((option) => ({ ...option, count: counts?.get(option.value) })),
          ]}
          value={status ?? "all"}
          onChange={(value) => setSearch({ status: isStatus(value) ? value : undefined })}
        />

        {applications.isError && <ErrorMessage>{String(applications.error)}</ErrorMessage>}
        {applications.isPending && (
          <output className="h-32 panel p-5 text-sm text-zinc-500 motion-safe:animate-pulse">
            Searching…
          </output>
        )}
        {rows?.length === 0 && !applications.isPlaceholderData && (
          <EmptyState className="bg-surface py-10">
            <Icon
              name={filtered ? "search" : "spark"}
              className="mx-auto mb-2 size-6 text-accent"
            />
            <h3 className="mb-1 font-serif text-xl font-semibold text-zinc-900">
              {filtered ? "No matching applications" : "Ready for your first application?"}
            </h3>
            {filtered ? (
              <>
                <p>Try a shorter company name or broaden your search.</p>
                <Button
                  variant="link"
                  className="mt-2"
                  onClick={() => setSearch({ q: undefined, status: undefined })}
                >
                  Clear search and filters
                </Button>
              </>
            ) : (
              <>
                <p>
                  Ask your AI assistant to record each application through the hopesndreams MCP
                  server.
                </p>
                <Link
                  to="/profile"
                  className="mt-4 inline-block font-semibold text-accent hover:underline"
                >
                  Start with your profile →
                </Link>
              </>
            )}
          </EmptyState>
        )}

        {rows && rows.length > 0 && (
          <div
            inert={applications.isPlaceholderData}
            aria-busy={applications.isPlaceholderData}
            className="overflow-hidden panel aria-busy:opacity-70"
          >
            <table className="w-full table-fixed text-left text-sm">
              <thead className="border-b border-zinc-200 bg-zinc-50 text-xs text-zinc-500">
                <tr>
                  <th className="py-3 pl-5 font-medium">Position</th>
                  <th className="w-[22%] py-3 pr-4 font-medium">Location</th>
                  <th className="w-32 py-3 pr-4 font-medium">Applied</th>
                  <th className="w-36 py-3 font-medium">Status</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-zinc-100">
                {rows.map((app) => (
                  <tr
                    key={app.id}
                    className="group relative focus-within:bg-zinc-100 hover:bg-zinc-50"
                  >
                    <td aria-label={app.title + " · " + employer(app)} className="py-4 pr-4 pl-5">
                      <div className="flex items-center gap-3">
                        <span
                          aria-hidden="true"
                          className="hidden size-10 shrink-0 items-center justify-center rounded-xl bg-zinc-100 font-serif text-lg font-bold text-accent md:flex"
                        >
                          {(app.company || app.agency)?.trim().charAt(0).toUpperCase()}
                        </span>
                        <div>
                          <Link
                            onKeyDown={navigateResults}
                            data-result
                            to="/applications/$id"
                            params={{ id: String(app.id) }}
                            className="block font-semibold group-hover:text-accent after:absolute after:inset-0"
                          >
                            {app.title}
                          </Link>
                          <span className="text-[13px] text-zinc-500">{employer(app)}</span>
                        </div>
                      </div>
                    </td>
                    <td className="py-3 pr-4 text-[13px] text-zinc-600">
                      {[app.location, app.workMode && workModeLabels[app.workMode]]
                        .filter(Boolean)
                        .join(" · ") || "—"}
                    </td>
                    <td className="py-3 pr-4 text-[13px] whitespace-nowrap text-zinc-600">
                      {formatDate(app.appliedOn)}
                    </td>
                    <td className="py-3 pr-4">
                      <div className="flex items-center justify-between">
                        <StatusBadge status={app.status} />
                        <Icon
                          name="arrow"
                          className="size-4 text-zinc-400 group-hover:text-accent"
                        />
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
        {rows && rows.length > 0 && (
          <div className="flex justify-between text-xs text-zinc-500">
            <output>
              {applications.isPlaceholderData ? (
                "Searching…"
              ) : (
                <>
                  {rows.length === searchLimit ? "Showing latest " : ""}
                  {rows.length} application{rows.length === 1 ? "" : "s"}
                </>
              )}
            </output>
            <span>↑ ↓ to navigate · Enter to open</span>
          </div>
        )}
      </section>
    </main>
  );
}
