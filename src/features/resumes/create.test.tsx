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
import { afterEach, expect, test, vi } from "vitest";

import type { Resume } from "../../bindings/Resume.ts";
import type { ResumeContent } from "../../bindings/ResumeContent.ts";
import { commands } from "../../lib/commands.ts";
import { routeTree } from "../../routeTree.gen.ts";

const profile: ResumeContent = {
  basics: {
    name: "Alex Example",
    headline: "Developer",
    location: "",
    links: [],
    phone: "",
    email: "",
    summary: "",
    footerNote: "",
  },
  experience: [],
  skills: [],
  education: [],
  certifications: [],
  languages: [],
  projects: [],
  customSections: [],
};

function input(selector: string) {
  const field = document.querySelector<HTMLInputElement>(selector);
  if (!field) throw new Error("Missing field " + selector);
  return field;
}

function typeInto(field: HTMLInputElement, value: string) {
  // Use the native setter so React receives the input as a user edit.
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set?.call(field, value);
  field.dispatchEvent(new Event("input", { bubbles: true }));
}

afterEach(() => {
  notifyManager.setScheduler(defaultScheduler);
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

test("a draft previews profile content and creates one CV with edits on first Save", async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  notifyManager.setScheduler(queueMicrotask);
  vi.spyOn(commands, "listTemplates").mockResolvedValue([{ name: "classic", builtIn: true }]);
  vi.spyOn(commands, "listResumes").mockResolvedValue([]);
  vi.spyOn(commands, "profileResumeContent").mockResolvedValue(profile);
  const preview = vi.spyOn(commands, "renderResumePreview").mockResolvedValue("<p>Preview</p>");
  const create = vi.spyOn(commands, "createResume");
  const get = vi.spyOn(commands, "getResume");
  const history = createMemoryHistory({ initialEntries: ["/resumes"] });
  const router = createRouter({ routeTree, history });
  const client = new QueryClient();
  const host = document.body.appendChild(document.createElement("div"));
  const root = createRoot(host);
  try {
    await router.load();
    await router.preloadRoute({ to: "/resumes/$id", params: { id: "new" } });
    await act(async () =>
      root.render(
        <QueryClientProvider client={client}>
          <RouterProvider router={router} />
        </QueryClientProvider>,
      ),
    );
    await act(async () => typeInto(input("form input[required]"), "Test CV"));
    await act(async () =>
      document.querySelector<HTMLButtonElement>("form button[type=submit]")!.click(),
    );
    expect(history.location.pathname).toBe("/resumes/new");
    expect(preview).toHaveBeenCalledWith(profile, "classic");
    expect(get).not.toHaveBeenCalled();
    const name = input("#resume-Basics input");
    await act(async () => typeInto(name, "Edited name"));
    const content = { ...profile, basics: { ...profile.basics, name: "Edited name" } };
    const draft = { name: "Test CV", template: "classic", content };
    const saved: Resume = { ...draft, id: 42, exports: [], createdAt: "", updatedAt: "" };
    expect(create).not.toHaveBeenCalled();
    const pending = Promise.withResolvers<Resume>();
    create.mockReturnValue(pending.promise);
    get.mockResolvedValue(saved);
    await act(async () =>
      document.querySelector<HTMLButtonElement>("button[aria-keyshortcuts]")!.click(),
    );
    expect(create).toHaveBeenCalledExactlyOnceWith(draft);
    await act(async () => typeInto(name, "More edits"));
    await act(async () => pending.resolve(saved));
    expect(history.location.href).toBe("/resumes/42");
    expect(history.length).toBe(2);
    expect(name.isConnected).toBe(true);
    expect(name.value).toBe("More edits");
  } finally {
    await act(async () => root.unmount());
    host.remove();
    client.clear();
  }
});
