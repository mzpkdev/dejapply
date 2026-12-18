import {
  hashKey,
  useIsMutating,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { useEffect } from "react";

import type { JobBoard } from "../../bindings/JobBoard.ts";
import type { PositionQuery } from "../../bindings/PositionQuery.ts";
import { commands } from "../../lib/commands.ts";
import { toaster } from "../../ui-toolkit/index.ts";

export const boardNames = {
  no_fluff_jobs: "No Fluff Jobs",
  just_join_it: "Just Join IT",
  the_protocol: "theprotocol.it",
  solid_jobs: "Solid.jobs",
  bulldogjob: "Bulldogjob",
  pracuj: "Pracuj.pl",
  civil_service: "Civil service",
  coi: "COI",
  manual: "Manual",
} satisfies Record<JobBoard, string>;

type Request = { keyword: string; remote: boolean; page: number; background: boolean };

function useBoard(board: JobBoard, query: PositionQuery) {
  const client = useQueryClient();
  const key = ["sync", board];
  const pending = useIsMutating({ mutationKey: key }) > 0;
  const { mutate, mutateAsync, error, variables } = useMutation({
    mutationKey: key,
    scope: { id: board },
    networkMode: "always",
    mutationFn: ({ keyword, remote, page, background }: Request) =>
      commands.syncPositions(board, keyword, remote, page, background),
    // A later page may fail after earlier ones were committed.
    onSettled: () => client.invalidateQueries({ queryKey: ["positions"] }),
  });

  // Independent timers keep the first page current. Only explicit searches send
  // keywords to the boards. The store skips a fresh source when reopening.
  useEffect(() => {
    let stopped = false;
    let timer: number;
    const schedule = () => {
      if (!stopped) timer = window.setTimeout(refresh, 180_000);
    };
    function refresh() {
      if (client.isMutating({ mutationKey: ["sync", board] })) {
        schedule();
        return;
      }
      void mutateAsync({ keyword: "", remote: false, page: 1, background: true }).then(
        schedule,
        schedule,
      );
    }
    refresh();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
  }, [board, client, mutateAsync]);

  return {
    board,
    pending,
    error:
      variables?.keyword === query.keyword && variables.remote === (query.workMode === "remote")
        ? error
        : null,
    retry: () => variables && mutate({ ...variables, background: false }),
    mutate,
  };
}

export function usePositions(query: PositionQuery) {
  const client = useQueryClient();
  const { limit, ...filters } = query;
  const filterKey = hashKey([filters]);
  const results = useQuery({
    queryKey: ["positions", filterKey, limit],
    placeholderData: (previous, previousQuery) =>
      previousQuery?.queryKey[1] === filterKey ? previous : undefined,
    queryFn: () => commands.listPositions(query),
    networkMode: "always",
    retry: false,
  });
  // Keep the hooks mounted so changing a local filter never starts another sync.
  const boards = [
    useBoard("no_fluff_jobs", query),
    useBoard("just_join_it", query),
    useBoard("the_protocol", query),
    useBoard("solid_jobs", query),
    useBoard("bulldogjob", query),
    useBoard("pracuj", query),
    useBoard("civil_service", query),
    useBoard("coi", query),
  ]
    .filter((b) => !query.board || query.board === b.board)
    .map((b) => {
      const sync = results.data?.syncs.find((s) => s.board === b.board);
      return {
        ...b,
        sync,
        fetch: (page = 1) =>
          b.mutate({
            keyword: query.keyword,
            remote: query.workMode === "remote",
            page,
            background: false,
          }),
      };
    });

  const dismiss = useMutation({
    networkMode: "always",
    mutationFn: ({ id, dismissed }: { id: number; dismissed: boolean }) =>
      commands.dismissPosition(id, dismissed),
    onSuccess: () => client.invalidateQueries({ queryKey: ["positions"] }),
    onError: (error) =>
      toaster.error({ title: "Couldn’t update position", description: String(error) }),
  });
  return { boards, results, dismiss };
}
