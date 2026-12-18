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
  expiresAt: null,
};

test("saved positions stay usable during a slow or failed sync, and local filters do not scrape", async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  notifyManager.setScheduler(queueMicrotask);
  const pending = Promise.withResolvers<void>();
  const sync = vi.spyOn(commands, "syncPositions").mockImplementation(async (board) => {
    if (board === "just_join_it") throw new Error("offline");
    await pending.promise;
  });
  const now = new Date().toISOString();
  const earlier = { ...role, title: "Test Engineer", slug: "older", externalId: "122" };
  let dismissed = false;
  const local = vi.spyOn(commands, "listPositions").mockImplementation(async () => ({
    total: dismissed ? 0 : 1,
    groups: dismissed
      ? []
      : [
          {
            id: 8,
            listings: [role],
            appliedId: 7,
            duplicateOf: earlier,
            similarId: null,
            firstSeen: now,
            lastSeen: now,
            salaryChangedAt: null,
            dismissed: false,
            expired: false,
          },
        ],
    syncs: [{ board: role.board, lastSuccess: now, page: 2, hasMore: true }],
  }));
  const dismiss = vi.spyOn(commands, "dismissPosition").mockImplementation(async (_, hidden) => {
    dismissed = hidden;
  });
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
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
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
    expect(host.textContent).toContain("Updating 7 of 8 sources");
    expect(sync.mock.calls.map(([board]) => board).toSorted()).toEqual([
      "bulldogjob",
      "civil_service",
      "coi",
      "just_join_it",
      "no_fluff_jobs",
      "pracuj",
      "solid_jobs",
      "the_protocol",
    ]);
    expect(sync).toHaveBeenCalledTimes(8);
    // A slow source does not hold the other board's scheduled update.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(180_000);
    });
    expect(sync).toHaveBeenCalledTimes(9);
    expect(sync.mock.lastCall).toEqual(["just_join_it", "", false, 1, true]);
    await act(async () => pending.resolve());
    sync.mockClear();
    expect(host.textContent).toContain("No Fluff Jobs · Page 2");
    await click("Filters");
    const enter = async (placeholder: string, value: string) => {
      const field = host.querySelector<HTMLInputElement>(`input[placeholder="${placeholder}"]`)!;
      await act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(
          field,
          value,
        );
        field.dispatchEvent(new Event("input", { bubbles: true }));
      });
    };
    await enter("Any city", "Gdansk");
    await enter("Any company", "Acme");
    await enter("e.g. TypeScript", "TypeScript");
    await enter("Any", "15000");
    await act(async () => vi.advanceTimersByTimeAsync(180));
    expect(local.mock.lastCall?.[0]).toMatchObject({
      city: "Gdansk",
      company: "Acme",
      skill: "TypeScript",
      minimumPln: 15000,
      payPeriod: "month",
    });
    await click("Filters (4)");
    expect(host.textContent).toContain("Gdansk · Acme · TypeScript");
    await click("Clear filters");
    await act(async () => vi.advanceTimersByTimeAsync(180));
    expect(local.mock.lastCall?.[0]).toMatchObject({
      city: "",
      company: "",
      skill: "",
      minimumPln: null,
      limit: 60,
    });
    expect(sync).not.toHaveBeenCalled();
    await click("Load more from boards");
    expect(sync).toHaveBeenCalledWith(role.board, "", false, 3, false);
    expect(sync).toHaveBeenCalledTimes(1);
    await act(async () => host.querySelector<HTMLInputElement>("input[type=checkbox]")!.click());
    expect(local.mock.lastCall?.[0].workMode).toBe("remote");
    await act(async () => client.invalidateQueries());
    expect(sync).toHaveBeenCalledTimes(1);
    await click("Search boards");
    expect(sync).toHaveBeenCalledWith(role.board, "", true, 1, false);
    expect(sync).toHaveBeenCalledTimes(9);
    expect(sync).toHaveBeenCalledWith("pracuj", "", true, 1, false);
    expect(host.textContent).toContain("Possible duplicate");
    await click("Test Engineer");
    expect(open).toHaveBeenLastCalledWith(earlier);
    const civil = host.querySelector<HTMLInputElement>('input[type=radio][value="civil_service"]')!;
    await act(async () => civil.click());
    expect(local.mock.lastCall?.[0].board).toBe("civil_service");
    expect(sync).toHaveBeenCalledTimes(9);
    const coi = host.querySelector<HTMLInputElement>('input[type=radio][value="coi"]')!;
    await act(async () => coi.click());
    expect(local.mock.lastCall?.[0].board).toBe("coi");
    expect(sync).toHaveBeenCalledTimes(9);
    const filter = host.querySelector<HTMLInputElement>('input[type=radio][value="solid_jobs"]')!;
    await act(async () => filter.click());
    expect(local.mock.lastCall?.[0].board).toBe("solid_jobs");
    expect(host.textContent).toContain("Up to 30 public listings");
    expect(sync).toHaveBeenCalledTimes(9);
    await click("Search boards");
    expect(sync.mock.lastCall).toEqual(["solid_jobs", "", true, 1, false]);
    await click("Remove");
    expect(dismiss).toHaveBeenCalledWith(8, true);
    expect(host.textContent).toContain("No matching saved positions");
    expect(sync).toHaveBeenCalledTimes(10);
  } finally {
    await act(async () => root.unmount());
    host.remove();
    client.clear();
    notifyManager.setScheduler(defaultScheduler);
    vi.useRealTimers();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  }
});

test("manual positions keep form data on failure and switch to local results after saving", async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  notifyManager.setScheduler(queueMicrotask);
  const local = vi
    .spyOn(commands, "listPositions")
    .mockResolvedValue({ total: 0, groups: [], syncs: [] });
  const sync = vi.spyOn(commands, "syncPositions").mockResolvedValue();
  const add = vi
    .spyOn(commands, "addPosition")
    .mockRejectedValueOnce("Already saved")
    .mockResolvedValue(23);
  const router = createRouter({
    routeTree,
    history: createMemoryHistory({ initialEntries: ["/positions"] }),
  });
  const client = new QueryClient();
  const host = document.body.appendChild(document.createElement("div"));
  const root = createRoot(host);
  try {
    await router.load();
    await act(async () =>
      root.render(
        <QueryClientProvider client={client}>
          <RouterProvider router={router} />
        </QueryClientProvider>,
      ),
    );
    const trigger = [...host.querySelectorAll("button")].find(
      (b) => b.textContent.trim() === "Add position",
    )!;
    await act(async () => trigger.click());
    const form = document.querySelector<HTMLFormElement>('[role="dialog"] form')!;
    const set = (name: string, value: string) => {
      form.querySelector<HTMLInputElement>(`[name="${name}"]`)!.value = value;
    };
    set("url", "https://careers.example.org/jobs/1");
    set("company", " Acme ");
    set("title", "Developer");
    set("workMode", "hybrid");
    set("skills", "Rust, TypeScript, ");
    const submit = async () =>
      act(async () => {
        form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
      });
    await submit();
    expect(form.textContent).toContain("Already saved");
    set("url", "https://careers.example.org/jobs/2");
    await submit();
    expect(add).toHaveBeenLastCalledWith({
      url: "https://careers.example.org/jobs/2",
      company: "Acme",
      title: "Developer",
      cities: [],
      workMode: "hybrid",
      skills: ["Rust", "TypeScript"],
      seniority: [],
    });
    expect(local.mock.lastCall?.[0].board).toBe("manual");
    expect(host.textContent).not.toContain("Refresh");
    expect(sync).toHaveBeenCalledTimes(8);
  } finally {
    await act(async () => root.unmount());
    host.remove();
    client.clear();
    notifyManager.setScheduler(defaultScheduler);
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  }
});
