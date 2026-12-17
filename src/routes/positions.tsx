import { Link, createFileRoute } from "@tanstack/react-router";
import { useState } from "react";

import type { Position } from "../bindings/Position.ts";
import type { PositionGroup } from "../bindings/PositionGroup.ts";
import { boardNames, usePositions } from "../features/positions/usePositions.ts";
import { commands } from "../lib/commands.ts";
import { formatSalary, workModeLabels } from "../lib/format.ts";
import {
  Button,
  ChipGroup,
  EmptyState,
  ErrorMessage,
  Icon,
  Input,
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

function PositionRow({ group, board: selectedBoard }: { group: PositionGroup; board: string }) {
  const p = group.listings.find((item) => item.board === selectedBoard) ?? group.listings[0]!;
  const paid = group.listings.flatMap(({ salary, board }) =>
    salary ? [{ ...formatSalary(salary), board }] : [],
  );
  const sharedPay =
    paid.length === group.listings.length &&
    paid.every((pay) => pay.amount === paid[0]?.amount && pay.contract === paid[0]?.contract);
  const applicationId = group.appliedId ?? group.similarId;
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
      </td>
      <td className="py-3 pr-3">
        {mode || city || "—"}
        {mode && city && p.workMode !== "remote" && (
          <div className="mt-0.5 text-xs text-zinc-500" title={p.cities.join(", ")}>
            {city}
            {p.cities.length > 1 && ` +${p.cities.length - 1}`}
          </div>
        )}
      </td>
      <td className="py-3 pr-4">
        <div className="capitalize">{p.seniority.join(" / ") || "—"}</div>
        <div className="mt-0.5 text-xs text-zinc-500" title={p.skills.join(", ")}>
          {p.skills.slice(0, 3).join(" · ")}
        </div>
      </td>
      <td className="py-3 pr-2 tabular-nums">
        {paid.length === 0 && <span className="text-zinc-500">Undisclosed</span>}
        {(sharedPay ? paid.slice(0, 1) : paid).map((pay) => (
          <div key={pay.board} className="not-first:mt-1">
            <div className="font-medium text-sage">{pay.amount}</div>
            <div className="mt-0.5 text-xs text-zinc-500">
              {pay.contract}
              {!sharedPay && ` · ${boardNames[pay.board]}`}
            </div>
          </div>
        ))}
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
        {group.listings.length > 1 && (
          <span className="text-xs text-zinc-500">Possible duplicate</span>
        )}
      </td>
    </tr>
  );
}

function Positions() {
  const [draft, setDraft] = useState("");
  const [keyword, setKeyword] = useState("");
  const [remote, setRemote] = useState(false);
  const [board, setBoard] = useState("all");
  const { boards, groups } = usePositions(keyword, remote);
  const busy = boards.some((b) => b.loading) || groups.isFetching;
  const visibleBoards = boards.filter((b) => board === "all" || b.board === board);
  const rows = groups.data?.filter(
    (g) => board === "all" || g.listings.some((p) => p.board === board),
  );
  const refresh = () => visibleBoards.forEach((b) => void b.refresh());

  return (
    <main className="page-width page-spacing">
      <div className="mb-5 flex items-center justify-between gap-5 [@media(max-height:650px)]:mb-2">
        <h1 className="page-title max-[900px]:text-[2rem]">Available positions</h1>
        <form
          className="flex w-[43%] max-w-[410px] items-center gap-2"
          onSubmit={(event) => {
            event.preventDefault();
            if (draft.trim() === keyword) refresh();
            else setKeyword(draft.trim());
          }}
        >
          <div className="relative flex min-w-0 flex-1 items-center">
            <Icon
              name="search"
              className="pointer-events-none absolute left-2 size-[18px] text-zinc-500"
            />
            <Input
              type="search"
              aria-label="Search positions"
              placeholder="Role, skill or company…"
              maxLength={120}
              className="h-10 min-w-0 pl-9 text-base max-[980px]:text-sm"
              value={draft}
              onChange={(event) => setDraft(event.target.value)}
            />
          </div>
          <Button type="submit" variant="primary" disabled={busy && draft.trim() === keyword}>
            Search
          </Button>
        </form>
      </div>
      <div className="flex items-center justify-between border-b border-zinc-200">
        <div className="-mb-px">
          <ChipGroup
            label="Job board"
            value={board}
            onChange={setBoard}
            options={[
              { value: "all", label: "All sources", count: groups.data?.length },
              ...boards.map((b) => ({
                value: b.board,
                label: boardNames[b.board],
                count: groups.data?.filter((g) => g.listings.some((p) => p.board === b.board))
                  .length,
              })),
            ]}
          />
        </div>
        <div className="flex items-center gap-5 text-sm max-[980px]:text-xs">
          <label className="flex cursor-pointer items-center gap-2">
            <input
              type="checkbox"
              className="size-3.5 accent-accent"
              checked={remote}
              onChange={(event) => setRemote(event.target.checked)}
            />
            Remote only
          </label>
          <Button
            variant="ghost"
            size="xs"
            className="text-sm max-[980px]:text-xs"
            disabled={busy}
            onClick={refresh}
          >
            <Icon name="refresh" className="mr-1" /> Refresh
          </Button>
        </div>
      </div>
      {keyword && (
        <Button
          variant="ghost"
          size="sm"
          className="mt-2"
          aria-label="Clear search"
          onClick={() => {
            setKeyword("");
            setDraft("");
          }}
        >
          Results for “{keyword}” <Icon name="close" />
        </Button>
      )}
      {visibleBoards.map(
        (b) =>
          b.error && (
            <ErrorMessage key={b.board} className="my-3" role="alert">
              {boardNames[b.board]} · {String(b.error)}{" "}
              <Button
                variant="link"
                size="xs"
                onClick={() => void (b.more ? b.loadMore() : b.refresh())}
              >
                Try again
              </Button>
            </ErrorMessage>
          ),
      )}
      {groups.error && <ErrorMessage role="alert">{String(groups.error)}</ErrorMessage>}
      {busy && (
        <output className="my-3 block text-sm text-zinc-500 motion-safe:animate-pulse">
          Finding positions…
        </output>
      )}
      {!busy && rows?.length === 0 && visibleBoards.some((b) => !b.error) && (
        <EmptyState>
          <h2 className="mb-1 font-serif text-xl font-semibold text-zinc-900">
            No matching positions
          </h2>
          <Button
            variant="link"
            onClick={() => {
              setKeyword("");
              setDraft("");
              setBoard("all");
              setRemote(false);
            }}
          >
            Clear search and filters
          </Button>
        </EmptyState>
      )}
      {rows && rows.length > 0 && (
        <table className="w-full table-fixed text-left">
          <thead className="border-b border-zinc-200 text-xs text-zinc-500">
            <tr className="h-11">
              <th className="pl-2 font-medium">Position & company</th>
              <th className="w-[14%] font-medium">Location</th>
              <th className="w-[19%] font-medium">Level & skills</th>
              <th className="w-[22%] font-medium">Salary</th>
              <th className="w-[15%] font-medium">Source</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-zinc-200/70">
            {rows.map((group) => (
              <PositionRow
                key={group.listings[0]!.board + group.listings[0]!.slug}
                group={group}
                board={board}
              />
            ))}
          </tbody>
        </table>
      )}
      {visibleBoards.some((b) => b.more) && (
        <div className="mt-3 flex justify-center border-t border-zinc-200 pt-3">
          <Button
            variant="primary"
            disabled={busy}
            onClick={() =>
              visibleBoards.forEach((b) => {
                if (b.more) void b.loadMore();
              })
            }
          >
            Load more <Icon name="arrowDown" />
          </Button>
        </div>
      )}
    </main>
  );
}
