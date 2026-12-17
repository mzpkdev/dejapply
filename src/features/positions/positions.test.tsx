// @vitest-environment happy-dom
import {
  QueryClient,
  QueryClientProvider,
  defaultScheduler,
  notifyManager,
} from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, test, vi } from "vitest";

import type { Position } from "../../bindings/Position.ts";
import { commands } from "../../lib/commands.ts";
import { routeTree } from "../../routeTree.gen.ts";

const role: Position = {
  title: "Test Developer",
  company: "Acme",
  board: "no_fluff_jobs",
  externalId: "123",
  slug: "dev",
  workMode: "remote",
  cities: [],
  seniority: ["Senior"],
  skills: ["TypeScript"],
  salary: null,
};

test("positions survive a board failure, load cumulative results once and refresh independently of the journal", async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  notifyManager.setScheduler(queueMicrotask);
  const search = vi
    .spyOn(commands, "searchPositions")
    .mockImplementation(async (board, _, remote, page) => {
      if (board === "just_join_it" && !remote) throw new Error("offline");
      const listings = remote ? [] : [role];
      if (page === 2) listings.push({ ...role, slug: "dev2", externalId: "456" });
      return { listings, hasMore: page === 1 && !remote };
    });
  const compare = vi
    .spyOn(commands, "groupPositions")
    .mockImplementation(async (listings) =>
      listings.map((p) => ({ listings: [p], appliedId: 7, similarId: null })),
    );
  const open = vi.spyOn(commands, "openPosition").mockResolvedValue();
  const router = createRouter({
    routeTree,
    history: createMemoryHistory({ initialEntries: ["/positions"] }),
  });
  const client = new QueryClient();
  const host = document.body.appendChild(document.createElement("div"));
  const root = createRoot(host);
  const click = async (label: string) => {
    const button = [...host.querySelectorAll("button")].find((b) => b.textContent.trim() === label);
    if (!button) throw new Error("Missing button " + label);
    await act(async () => button.click());
  };
  try {
    await router.load();
    await act(async () =>
      root.render(
        <QueryClientProvider client={client}>
          <RouterProvider router={router} />
        </QueryClientProvider>,
      ),
    );
    expect(host.textContent).toContain("offline");
    expect(host.querySelector('a[href="/applications/7"]')?.textContent).toContain(
      "Already applied",
    );
    await click("Test Developer");
    expect(open).toHaveBeenCalledWith(role);
    await click("Load more");
    expect(host.querySelectorAll("tbody tr")).toHaveLength(2);
    expect(search).toHaveBeenCalledTimes(3);
    await click("Refresh");
    expect(host.querySelectorAll("tbody tr")).toHaveLength(1);
    expect(search).toHaveBeenCalledTimes(5);
    compare.mockClear();
    await act(async () => client.invalidateQueries({ queryKey: ["positions"] }));
    expect(compare).toHaveBeenCalledOnce();
    expect(search).toHaveBeenCalledTimes(5);
    await act(async () => host.querySelector<HTMLInputElement>("input[type=checkbox]")!.click());
    expect(host.textContent).toContain("No matching positions");
    expect(host.textContent).not.toContain("offline");
  } finally {
    await act(async () => root.unmount());
    host.remove();
    client.clear();
    notifyManager.setScheduler(defaultScheduler);
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  }
});
