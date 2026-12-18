import { Link, createFileRoute } from "@tanstack/react-router";
import { memo, useState } from "react";

import type { JobBoard } from "../bindings/JobBoard.ts";
import type { Position } from "../bindings/Position.ts";
import type { PositionGroup } from "../bindings/PositionGroup.ts";
import type { PositionView } from "../bindings/PositionView.ts";
import { AddPosition } from "../features/positions/AddPosition.tsx";
import {
  activeFilters,
  initialFilters,
  PositionFilters,
  type Filters,
} from "../features/positions/PositionFilters.tsx";
import { boardNames, usePositions } from "../features/positions/usePositions.ts";
import { commands } from "../lib/commands.ts";
import { formatSalary, workModeLabels } from "../lib/format.ts";
import { useDebounced } from "../lib/useDebounced.ts";
import {
  Button,
  ChipGroup,
  EmptyState,
  ErrorMessage,
  Icon,
  Input,
  Select,
  toaster,
} from "../ui-toolkit/index.ts";

export const Route = createFileRoute("/positions")({ component: Positions });

function openPosting(position: Position) {
  void commands
    .openPosition(position)
    .catch((error: unknown) =>
      toaster.error({ title: "Couldn’t open the posting", description: String(error) }),
    );
}

const PositionRow = memo(function PositionRow({
  group,
  showCity,
  isNew,
  onDismiss,
}: {
  group: PositionGroup;
  showCity: boolean;
  isNew: boolean;
  onDismiss: ReturnType<typeof usePositions>["dismiss"]["mutate"];
}) {
  const p = group.listings[0]!;
  const paid = group.listings.flatMap(({ salary, salaryText, board }) =>
    salary
      ? [{ ...formatSalary(salary), board }]
      : salaryText
        ? [{ amount: salaryText, contract: "Period unspecified", board }]
        : [],
  );
  const sharedPay =
    paid.length === group.listings.length &&
    paid.every((pay) => pay.amount === paid[0]?.amount && pay.contract === paid[0]?.contract);
  const applicationId = group.appliedId ?? group.similarId;
  const earlier = group.duplicateOf;
  const action = group.dismissed ? "Restore" : earlier ? "Remove" : "Dismiss";

  const city = p.cities[0];
  const mode = p.workMode && workModeLabels[p.workMode];
  return (
    <tr className="align-top text-sm focus-within:bg-zinc-100 hover:bg-zinc-100 max-[980px]:text-xs">
      <td className="py-3 pr-4 pl-2">
        <Button
          variant="link"
          size="xs"
          className="text-left text-base font-semibold text-zinc-900 hover:text-accent max-[980px]:text-sm"
          onClick={() => openPosting(p)}
        >
          {p.title}
        </Button>
        <div className="mt-0.5 text-zinc-600">
          {p.company}
          {isNew && !group.dismissed && !group.expired && (
            <span className="ml-2 inline-block text-xs font-semibold text-sage">New</span>
          )}
          {applicationId !== null && (
            <Link
              to="/applications/$id"
              params={{ id: String(applicationId) }}
              className="ml-2 font-semibold text-accent hover:underline"
            >
              {group.appliedId === null
                ? "Similar application"
                : group.listings.length > 1
                  ? "Application on file"
                  : "Already applied"}{" "}
              <Icon name="arrowRight" />
            </Link>
          )}
        </div>
        {earlier && (
          <div className="mt-1 flex flex-wrap items-baseline gap-x-2 text-xs">
            <span className="font-semibold text-amber-700">Possible duplicate</span>
            <Button
              variant="link"
              size="xs"
              className="text-left"
              aria-label={`Open earlier posting for ${earlier.title} on ${boardNames[earlier.board]}`}
              title={`${earlier.title} · ${boardNames[earlier.board]}`}
              onClick={() => openPosting(earlier)}
            >
              {earlier.title === p.title ? "Earlier post" : earlier.title}{" "}
              <Icon name="arrowUpRight" />
            </Button>
          </div>
        )}
      </td>
      <td className="py-3 pr-3">
        {mode || city || "—"}
        {mode && city && (showCity || p.workMode !== "remote") && (
          <div className="mt-0.5 text-xs text-zinc-500" title={p.cities.join(", ")}>
            {city}
            {p.cities.length > 1 && ` +${p.cities.length - 1}`}
          </div>
        )}
      </td>
      <td className="py-3 pr-4">
        <div className="capitalize">{p.seniority.join(" / ") || p.category || "—"}</div>
        <div className="mt-0.5 text-xs text-zinc-500" title={p.skills.join(", ")}>
          {p.skills.slice(0, 3).join(" · ")}
        </div>
      </td>
      <td className="py-3 pr-2 tabular-nums">
        {paid.length === 0 && (
          <span className="text-zinc-500">
            {group.listings.some(
              (l) =>
                l.board === "bulldogjob" ||
                l.board === "pracuj" ||
                l.board === "civil_service" ||
                l.board === "coi" ||
                l.board === "manual",
            )
              ? "See posting"
              : "Undisclosed"}
          </span>
        )}
        {(sharedPay ? paid.slice(0, 1) : paid).map((pay) => (
          <div key={pay.board} className="not-first:mt-1">
            <div className="font-medium text-sage">{pay.amount}</div>
            <div className="mt-0.5 text-xs text-zinc-500">
              {pay.contract}
              {!sharedPay && ` · ${boardNames[pay.board]}`}
            </div>
          </div>
        ))}
        {group.salaryChangedAt && (
          <span
            className="text-xs font-medium text-accent"
            title={new Date(group.salaryChangedAt).toLocaleString()}
          >
            Salary changed
          </span>
        )}
      </td>
      <td className="py-3">
        {group.listings.map((item) => (
          <Button
            key={item.board}
            variant="link"
            size="xs"
            className="block text-left text-sm max-[980px]:text-xs"
            onClick={() => openPosting(item)}
            aria-label={`Open ${item.title} on ${boardNames[item.board]}`}
          >
            {boardNames[item.board]} <Icon name="arrowUpRight" />
          </Button>
        ))}
      </td>
      <td className="py-3 text-right">
        <time
          dateTime={group.lastSeen}
          className="text-xs text-zinc-500"
          title={`First seen ${new Date(group.firstSeen).toLocaleString()} · Last seen ${new Date(group.lastSeen).toLocaleString()}`}
        >
          {new Date(group.lastSeen).toLocaleDateString("en-GB", { day: "numeric", month: "short" })}
        </time>
        <Button
          size="xs"
          variant="ghost"
          className="ml-auto block"
          onClick={() => onDismiss({ id: group.id, dismissed: !group.dismissed })}
          aria-label={`${action} ${p.title} at ${p.company}`}
          title={earlier ? "Hide this row. Restore it from Dismissed." : undefined}
        >
          {action}
        </Button>
      </td>
    </tr>
  );
});

const views = {
  available: "Available",
  new: "New in 24 hours",
  not_applied: "Not applied",
  salary_changed: "Salary changed",
  dismissed: "Dismissed",
  expired: "Expired",
} satisfies Record<PositionView, string>;

function isView(value: string): value is PositionView {
  return Object.hasOwn(views, value);
}

function isBoard(value: string): value is JobBoard {
  return Object.hasOwn(boardNames, value);
}

const sourceOptions = [
  { value: "all", label: "All sources" },
  ...Object.entries(boardNames).map(([value, label]) => ({ value, label })),
];

type Boards = ReturnType<typeof usePositions>["boards"];

function BoardStatus({ board: { board, sync, pending, error } }: { board: Boards[number] }) {
  return (
    <span>
      {boardNames[board]} · {sync && `Page ${sync.page} · `}
      {pending ? (
        "Updating…"
      ) : error ? (
        "Update failed"
      ) : sync ? (
        <time dateTime={sync.lastSuccess} title={new Date(sync.lastSuccess).toLocaleString()}>
          Updated{" "}
          {new Date(sync.lastSuccess).toLocaleString("en-GB", {
            day: "numeric",
            month: "short",
            hour: "2-digit",
            minute: "2-digit",
          })}
        </time>
      ) : (
        "Not searched yet"
      )}
    </span>
  );
}

function SourceStatus({ boards }: { boards: Boards }) {
  if (!boards.length) return null;
  if (boards.length === 1) {
    const source = boards[0]!;
    return (
      <div>
        {source.board === "solid_jobs" && "Up to 30 public listings · "}
        {source.board === "bulldogjob" && "Search by skill · "}
        <BoardStatus board={source} />
      </div>
    );
  }
  const pending = boards.filter((b) => b.pending).length;
  const updated = boards.filter((b) => b.sync && !b.error).length;
  return (
    <details className="group">
      <summary className="cursor-pointer list-none text-right hover:text-accent">
        {pending
          ? `Updating ${pending} of ${boards.length} sources…`
          : `${updated} of ${boards.length} sources searched`}
        <Icon name="chevronDown" className="ml-1 group-open:rotate-180" />
      </summary>
      <div className="mt-2 grid grid-cols-2 gap-x-6 gap-y-1 min-[1100px]:grid-cols-3">
        {boards.map((b) => (
          <BoardStatus key={b.board} board={b} />
        ))}
      </div>
    </details>
  );
}

const pageSize = 60;

function Positions() {
  const [draft, setDraft] = useState("");
  const keyword = useDebounced(draft.trim(), 180);
  const [expanded, setExpanded] = useState(false);
  const [filters, setFilters] = useState(initialFilters);
  const active = activeFilters(filters);
  const remote = filters.workMode === "remote";
  const [board, setBoard] = useState<JobBoard | null>(null);
  const [view, setView] = useState<PositionView>("available");
  const [limit, setLimit] = useState(pageSize);
  const update = (patch: Partial<Filters>) => {
    setFilters((current) => ({ ...current, ...patch }));
    setLimit(pageSize);
  };
  const city = useDebounced(filters.city.trim(), 180);
  const { boards, results, dismiss } = usePositions({
    ...filters,
    keyword,
    board,
    view,
    limit,
    city,
    company: useDebounced(filters.company.trim(), 180),
    skill: useDebounced(filters.skill.trim(), 180),
    minimumPln: useDebounced(filters.minimumPln, 180),
  });
  const rows = results.data?.groups ?? [];
  const total = results.data?.total ?? 0;
  const busy = boards.some((b) => b.pending);
  const sourceFilter = {
    label: "Job board",
    value: board ?? "all",
    options: sourceOptions,
    onChange: (value: string) => {
      setLimit(pageSize);
      setBoard(isBoard(value) ? value : null);
    },
  };
  const clear = () => {
    setDraft("");
    setBoard(null);
    setFilters(initialFilters);
    setView("available");
    setLimit(pageSize);
  };
  return (
    <main className="page-width page-spacing">
      <div className="mb-5 flex items-center justify-between gap-5 [@media(max-height:650px)]:mb-2">
        <h1 className="page-title max-[900px]:text-[2rem]">Available positions</h1>
        <form
          className="flex w-[48%] max-w-[474px] items-center gap-2"
          onSubmit={(event) => {
            event.preventDefault();
            boards.forEach((b) =>
              b.mutate({ keyword: draft.trim(), remote, page: 1, background: false }),
            );
          }}
        >
          <div className="relative flex min-w-0 flex-1 items-center">
            <Icon
              name="search"
              className="pointer-events-none absolute left-2 size-[18px] text-zinc-500"
            />
            <Input
              type="search"
              aria-label="Filter saved positions"
              placeholder="Filter saved positions…"
              maxLength={120}
              className="h-10 min-w-0 pl-9 text-base max-[980px]:text-sm"
              value={draft}
              onChange={(event) => {
                setLimit(pageSize);
                setDraft(event.target.value);
              }}
            />
          </div>
          {boards.length > 0 && (
            <Button
              type="submit"
              title="Fetch up to three pages from each selected board"
              variant="primary"
              className="shrink-0 max-[980px]:px-1"
              disabled={boards.every((b) => b.pending)}
            >
              {draft.trim() || remote ? "Search boards" : "Refresh"}{" "}
              <Icon name="refresh" className="ml-1" />
            </Button>
          )}
        </form>
      </div>
      <div className="flex items-center justify-between gap-2 border-b border-zinc-200">
        <div className="-mb-px max-[1199px]:hidden [&>div]:gap-x-4">
          <ChipGroup {...sourceFilter} />
        </div>
        <Select {...sourceFilter} hideLabel size="sm" className="w-40 min-[1200px]:hidden" />
        <div className="flex items-center gap-5 text-sm max-[980px]:text-xs">
          <label className="flex cursor-pointer items-center gap-2">
            <input
              type="checkbox"
              className="size-3.5 accent-accent"
              checked={remote}
              onChange={(event) => update({ workMode: event.target.checked ? "remote" : null })}
            />
            Remote only
          </label>
          <Select
            label="Show positions"
            hideLabel
            size="sm"
            className="w-36"
            value={view}
            onChange={(value) => {
              setLimit(pageSize);
              if (isView(value)) setView(value);
            }}
            options={Object.entries(views).map(([value, label]) => ({ value, label }))}
          />
        </div>
      </div>
      <div className="flex flex-wrap items-start justify-between gap-x-4 gap-y-1 pt-3 text-xs text-zinc-500">
        <div className="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-4 gap-y-1">
          <Button
            size="xs"
            variant="primary"
            className="text-sm"
            aria-expanded={expanded}
            aria-controls={expanded ? "position-filters" : undefined}
            onClick={() => setExpanded(!expanded)}
          >
            <Icon name="filters" className="mr-1" /> Filters
            {active.length > 0 && ` (${active.length})`}
          </Button>
          <AddPosition
            onSaved={() => {
              clear();
              setBoard("manual");
            }}
          />
          <output>
            {results.isPending
              ? "Reading saved positions…"
              : `${total} position${total === 1 ? "" : "s"}`}
          </output>
          {!!active.length && (
            <Button variant="link" size="xs" onClick={() => update(initialFilters)}>
              Clear filters
            </Button>
          )}
          {!expanded && !!active.length && (
            <span className="min-w-0 break-words text-zinc-700">{active.join(" · ")}</span>
          )}
        </div>
        <SourceStatus boards={boards} />
      </div>
      {expanded && <PositionFilters filters={filters} update={update} />}
      {boards.map(
        (b) =>
          b.error && (
            <ErrorMessage key={b.board} className="my-3" role="alert">
              {boardNames[b.board]} · {String(b.error)}{" "}
              <Button variant="link" size="xs" onClick={b.retry} disabled={b.pending}>
                Try again
              </Button>
            </ErrorMessage>
          ),
      )}
      {results.error && <ErrorMessage role="alert">{String(results.error)}</ErrorMessage>}
      {results.data && !rows.length && (
        <EmptyState>
          <h2 className="mb-1 font-serif text-xl font-semibold text-zinc-900">
            {busy ? "Looking for positions…" : "No matching saved positions"}
          </h2>
          {!busy && boards.length > 0 && (draft.trim() || remote) && (
            <p>Use Search boards to find more listings online.</p>
          )}
          {(draft || active.length > 0 || board || view !== "available") && (
            <Button variant="link" onClick={clear}>
              Clear search and filters
            </Button>
          )}
        </EmptyState>
      )}
      {rows.length > 0 && (
        <table className="w-full table-fixed text-left">
          <thead className="border-b border-zinc-200 text-xs text-zinc-500">
            <tr className="h-11">
              <th className="pl-2 font-medium">Position & company</th>
              <th className="w-[12%] font-medium">Location</th>
              <th className="w-[17%] font-medium">Level & skills</th>
              <th className="w-[20%] font-medium">Salary</th>
              <th className="w-[14%] font-medium">Source</th>
              <th className="w-[9%] text-right font-medium">Last seen</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-zinc-200/70">
            {rows.map((group) => (
              <PositionRow
                key={group.id}
                group={group}
                isNew={results.dataUpdatedAt - Date.parse(group.firstSeen) < 86_400_000}
                showCity={Boolean(city)}
                onDismiss={dismiss.mutate}
              />
            ))}
          </tbody>
        </table>
      )}
      <div className="mt-3 flex justify-center gap-4">
        {total > rows.length && (
          <Button variant="primary" onClick={() => setLimit(limit + pageSize)}>
            Show more saved positions <Icon name="arrowDown" />
          </Button>
        )}
        {view !== "dismissed" && view !== "expired" && boards.some((b) => b.sync?.hasMore) && (
          <Button
            variant="secondary"
            title="Continue from each board’s saved page, up to three more pages per board"
            disabled={busy}
            onClick={() =>
              boards.forEach((b) => {
                if (b.sync?.hasMore) b.fetch(b.sync.page + 1);
              })
            }
          >
            Load more from boards <Icon name="arrowDown" />
          </Button>
        )}
      </div>
    </main>
  );
}
