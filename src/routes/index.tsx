import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { Link, createFileRoute, useNavigate } from "@tanstack/react-router";

import type { Status } from "../bindings/Status.ts";
import {
  QuickFind,
  StatusBadge,
  countByStatus,
  navigateResults,
  searchLimit,
  statusFilters,
} from "../features/applications/index.ts";
import { commands, keys } from "../lib/commands.ts";
import { employer, formatDate, formatListDate, isStatus, workModeLabels } from "../lib/format.ts";
import { useToday } from "../lib/useToday.ts";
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
    matches.data && matches.data.length < searchLimit ? countByStatus(matches.data) : undefined;
  const filtered = Boolean(q || status);
  const rows = applications.data;
  const today = useToday();

  return (
    <main className="page-width page-spacing" data-results>
      <div className="mb-6 flex items-center justify-between gap-5 [@media(max-height:650px)]:mb-3">
        <h1 className="page-title">Applications</h1>
        <div className="relative flex w-[45%] max-w-[364px] items-center">
          <Icon
            name="search"
            className="pointer-events-none absolute left-2 size-[18px] text-zinc-500"
          />
          <Input
            onKeyDown={navigateResults}
            aria-label="Search applications"
            type="search"
            // oxlint-disable-next-line jsx-a11y/no-autofocus
            autoFocus
            placeholder="Company, role or posting…"
            value={q ?? ""}
            onChange={(event) => setSearch({ q: event.target.value || undefined })}
            className="h-10 min-w-0 pr-12 pl-9 text-base max-[980px]:text-sm"
          />
          <QuickFind showTrigger />
        </div>
      </div>
      <ChipGroup
        label="Filter by status"
        options={[
          { value: "all", label: "All", count: counts ? matches.data?.length : undefined },
          ...statusFilters.map((option) => ({ ...option, count: counts?.get(option.value) })),
        ]}
        value={status ?? "all"}
        onChange={(value) => setSearch({ status: isStatus(value) ? value : undefined })}
      />

      {applications.isError && <ErrorMessage>{String(applications.error)}</ErrorMessage>}
      {applications.isPending && (
        <output className="h-32 py-5 text-sm text-zinc-500 motion-safe:animate-pulse">
          Searching…
        </output>
      )}
      {rows?.length === 0 && !applications.isPlaceholderData && (
        <EmptyState>
          <Icon
            name={filtered ? "search" : "spark"}
            className="mx-auto mb-2 block size-6 text-accent"
          />
          <h2 className="mb-1 font-serif text-xl font-semibold text-zinc-900">
            {filtered ? "No matching applications" : "Ready for your first application?"}
          </h2>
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
                Start with your profile <Icon name="arrowRight" />
              </Link>
            </>
          )}
        </EmptyState>
      )}

      {rows && rows.length > 0 && (
        <div
          inert={applications.isPlaceholderData}
          aria-busy={applications.isPlaceholderData}
          className="aria-busy:opacity-70"
        >
          <table className="w-full table-fixed text-left text-base max-[980px]:text-sm">
            <thead className="border-b border-zinc-200 text-xs text-zinc-500">
              <tr className="h-[47px] [@media(max-height:650px)]:h-[38px]">
                <th className="w-[18%] pl-3 font-medium max-[980px]:w-[16%]">Company</th>
                <th className="font-medium">Position</th>
                <th className="w-[21%] font-medium">Location</th>
                <th aria-sort="descending" className="w-[12%] font-medium">
                  Applied <Icon name="arrowDown" />
                </th>
                <th className="w-[14%] font-medium max-[980px]:w-[17%]">Status</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-zinc-200/70">
              {/* WebKit needs a transform to contain each stretched link inside its table row. */}
              {rows.map((app) => (
                <tr
                  key={app.id}
                  className="group relative h-[57px] [transform:translate(0)] focus-within:bg-zinc-100 hover:bg-zinc-100 [@media(max-height:650px)]:h-[47px]"
                >
                  <td className="px-3 py-2">
                    <Link
                      onKeyDown={navigateResults}
                      data-result
                      to="/applications/$id"
                      params={{ id: String(app.id) }}
                      aria-label={employer(app) + " · " + app.title}
                      className="block font-semibold group-hover:text-accent after:absolute after:inset-0 focus:text-accent"
                    >
                      {employer(app)}
                    </Link>
                  </td>
                  <td className="py-2 pr-3">{app.title}</td>
                  <td className="py-2 pr-3 text-sm text-zinc-500 max-[980px]:text-xs">
                    {[app.location, app.workMode && workModeLabels[app.workMode]]
                      .filter(Boolean)
                      .join(" · ") || "—"}
                  </td>
                  <td className="py-2 pr-2 text-sm text-zinc-500 tabular-nums max-[980px]:text-xs">
                    <time dateTime={app.appliedOn} title={formatDate(app.appliedOn)}>
                      {formatListDate(app.appliedOn, today)}
                    </time>
                  </td>
                  <td className="py-2 pr-3">
                    <div className="flex items-center justify-between">
                      <StatusBadge status={app.status} className="max-[980px]:text-xs" />
                      <Icon
                        name="arrowUpRight"
                        className="pointer-events-none text-accent opacity-0 group-focus-within:opacity-100 group-hover:opacity-100"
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
        <div className="mt-5 flex justify-between text-xs text-zinc-500">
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
          <span>
            <span className="sr-only">Up and down arrows</span>
            <Icon name="arrowUp" />
            <Icon name="arrowDown" /> to navigate · Enter to open
          </span>
        </div>
      )}
    </main>
  );
}
