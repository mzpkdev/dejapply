import { useInfiniteQuery, useQuery, useQueryClient } from "@tanstack/react-query";

import type { JobBoard } from "../../bindings/JobBoard.ts";
import { commands } from "../../lib/commands.ts";

export const boardNames = {
  no_fluff_jobs: "No Fluff Jobs",
  just_join_it: "Just Join IT",
} satisfies Record<JobBoard, string>;

function useBoard(board: JobBoard, keyword: string, remote: boolean) {
  const client = useQueryClient();
  const queryKey = ["board", board, keyword, remote];
  const query = useInfiniteQuery({
    queryKey,
    queryFn: ({ pageParam }) => commands.searchPositions(board, keyword, remote, pageParam),
    initialPageParam: 1,
    getNextPageParam: (last, _, page) => (last.hasMore ? page + 1 : undefined),
    staleTime: Infinity,
    refetchOnWindowFocus: false,
    refetchOnReconnect: false,
    retry: false,
    networkMode: "always",
  });
  const pages = query.data?.pages ?? [];
  return {
    board,
    listings:
      board === "no_fluff_jobs"
        ? (pages.at(-1)?.listings ?? [])
        : pages.flatMap((page) => page.listings),
    updated: query.dataUpdatedAt,
    loading: query.isFetching,
    error: query.error,
    more: query.hasNextPage,
    loadMore: () => query.fetchNextPage(),
    // Start from page one instead of refetching every page the user loaded.
    refresh: () => client.resetQueries({ queryKey, exact: true }),
  };
}

export function usePositions(keyword: string, remote: boolean) {
  const nfj = useBoard("no_fluff_jobs", keyword, remote);
  const jj = useBoard("just_join_it", keyword, remote);
  const boards = [nfj, jj];
  const groups = useQuery({
    queryKey: ["positions", keyword, remote, nfj.updated, jj.updated],
    queryFn: () => {
      // Keep the boards' own ranking and give each a place at the top.
      const listings = [];
      for (let i = 0; i < Math.max(nfj.listings.length, jj.listings.length); i++) {
        const a = nfj.listings[i];
        const b = jj.listings[i];
        if (a) listings.push(a);
        if (b) listings.push(b);
      }
      return commands.groupPositions(listings);
    },
    enabled: boards.some((b) => b.updated > 0),
    // Keep the table mounted while comparing another page so scroll position survives.
    placeholderData: (previous, query) =>
      query?.queryKey[1] === keyword &&
      query.queryKey[2] === remote &&
      boards.some((b) => b.updated > 0)
        ? previous
        : undefined,
    staleTime: Infinity,
    networkMode: "always",
    retry: false,
    gcTime: 0,
  });
  return { boards, groups };
}
