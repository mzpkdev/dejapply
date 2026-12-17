import { useQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { useEffect, useRef, useState, type KeyboardEvent } from "react";

import { commands, keys } from "../../lib/commands.ts";
import { employer, formatDate } from "../../lib/format.ts";
import { Button, Dialog, Portal, ErrorMessage, Icon, Input } from "../../ui-toolkit/index.ts";
import { StatusBadge } from "./StatusBadge.tsx";

// Keep normal links and Tab order. Arrows move between results and back to the search field.
export function navigateResults(event: KeyboardEvent<HTMLElement>) {
  if (event.altKey || event.metaKey || event.ctrlKey || event.nativeEvent.isComposing) return;
  if (!["ArrowDown", "ArrowUp", "Enter"].includes(event.key)) return;
  const container = event.currentTarget.closest("[data-results]");
  if (!container || container.querySelector("[inert]")) return;
  const input = container.querySelector<HTMLInputElement>("input[type=search]");
  const links = [...container.querySelectorAll<HTMLAnchorElement>("a[data-result]")];
  const index = links.findIndex((link) => link === event.target);
  if (event.target !== input && index === -1) return;
  if (event.key === "Enter" && event.target === input) {
    event.preventDefault();
    links[0]?.click();
  }
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    const next = index + (event.key === "ArrowDown" ? 1 : -1);
    if (next < 0) input?.focus();
    else links[next]?.focus();
  }
}

export function QuickFind({ showTrigger = false }: { showTrigger?: boolean }) {
  const [open, setOpen] = useState(false);
  const [text, setText] = useState("");
  const input = useRef<HTMLInputElement>(null);
  const query = { text: text.trim() || undefined, limit: 10 };
  const results = useQuery({
    queryKey: keys.search(query),
    queryFn: () => commands.searchApplications(query),
    enabled: open,
  });

  useEffect(() => {
    function shortcut(event: globalThis.KeyboardEvent) {
      if (
        !(event.metaKey || event.ctrlKey) ||
        event.key.toLowerCase() !== "k" ||
        event.altKey ||
        event.isComposing
      )
        return;
      event.preventDefault();
      if (input.current) input.current.select();
      else if (!document.querySelector("[aria-modal=true]")) setOpen(true);
    }
    window.addEventListener("keydown", shortcut);
    return () => window.removeEventListener("keydown", shortcut);
  }, []);

  function changeOpen(next: boolean) {
    setOpen(next);
    if (!next) setText("");
  }

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(details) => changeOpen(details.open)}
      initialFocusEl={() => input.current}
      lazyMount
      unmountOnExit
    >
      {showTrigger && (
        <Dialog.Trigger asChild>
          <Button
            variant="ghost"
            aria-keyshortcuts="Control+k Meta+k"
            aria-label="Quick find"
            className="absolute right-2 flex shrink-0 items-center px-0 text-sm"
          >
            <kbd className="font-sans text-xs font-normal">Ctrl K</kbd>
          </Button>
        </Dialog.Trigger>
      )}
      <Portal>
        <Dialog.Backdrop className="fixed inset-0 z-40 bg-zinc-900/20" />
        <Dialog.Positioner className="fixed inset-0 z-50 flex items-start justify-center pt-[10vh]">
          <Dialog.Content
            className="flex max-h-[80vh] w-full max-w-xl flex-col gap-3 border border-zinc-200 bg-paper p-6"
            onKeyDown={navigateResults}
            data-results
          >
            <div className="flex items-center justify-between">
              <Dialog.Title className="font-serif text-xl font-semibold">
                Have I applied here?
              </Dialog.Title>
              <Dialog.CloseTrigger asChild>
                <Button variant="ghost" size="sm">
                  Close · Esc
                </Button>
              </Dialog.CloseTrigger>
            </div>
            <Input
              ref={input}
              type="search"
              aria-label="Find an application"
              placeholder="Company, role, location or posting text"
              value={text}
              onChange={(event) => setText(event.target.value)}
            />
            <Dialog.Description className="text-xs text-zinc-500">
              {query.text ? "Latest matches" : "Recent applications"} ·{" "}
              <span className="sr-only">Up and down arrows</span>
              <Icon name="arrowUp" />
              <Icon name="arrowDown" /> to move · Enter to open
            </Dialog.Description>
            {results.isError && <ErrorMessage>{String(results.error)}</ErrorMessage>}
            {results.isPending && <output>Searching…</output>}
            {results.data?.length === 0 && (
              <output className="p-3 text-sm text-zinc-500">
                {query.text
                  ? "No matches. Try a shorter company name or a keyword."
                  : "Your applications will appear here as you send them."}
              </output>
            )}
            <div className="scroll-pane p-1.5">
              {results.data?.map((app) => (
                <Link
                  key={app.id}
                  data-result
                  to="/applications/$id"
                  params={{ id: String(app.id) }}
                  onClick={() => changeOpen(false)}
                  className="flex items-center gap-3 px-3 py-2 text-sm hover:bg-zinc-100 focus:bg-zinc-100"
                >
                  <div className="min-w-0 flex-1">
                    <div className="truncate font-semibold">{employer(app)}</div>
                    <div className="truncate text-zinc-500">{app.title}</div>
                  </div>
                  <span className="text-xs text-zinc-500">{formatDate(app.appliedOn)}</span>
                  <StatusBadge status={app.status} />
                </Link>
              ))}
            </div>
            {results.data?.length === query.limit && (
              <Link
                to="/"
                search={{ q: query.text }}
                className="text-sm font-medium text-accent"
                onClick={() => changeOpen(false)}
              >
                See all results <Icon name="arrowRight" />
              </Link>
            )}
          </Dialog.Content>
        </Dialog.Positioner>
      </Portal>
    </Dialog.Root>
  );
}
