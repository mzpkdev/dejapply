import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useBlocker } from "@tanstack/react-router";
import { useState, useRef, useEffect } from "react";

import type { Resume } from "../../bindings/Resume.ts";
import { commands, keys } from "../../lib/commands.ts";
import {
  Button,
  Icon,
  cn,
  Select,
  ConfirmButton,
  TextField,
  UnsavedChangesDialog,
  toaster,
} from "../../ui-toolkit/index.ts";
import { AtsView } from "./AtsView.tsx";
import { editDraft, type Draft } from "./draft.ts";
import { ExportList } from "./ExportList.tsx";
import { ResumeEditor } from "./ResumeEditor.tsx";
import { ResumePreview } from "./ResumePreview.tsx";
import { TemplateSelect } from "./TemplateSelect.tsx";

export function ResumeBuilder({
  resume,
  profile,
  onCreated,
}: {
  resume: Resume | (Draft & { id?: undefined });
  profile: Draft["content"] | undefined;
  onCreated: (id: number) => Promise<void>;
}) {
  const isNew = resume.id === undefined;
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState<Draft | null>(null);

  const [tagPending, setTagPending] = useState(false);
  const base: Draft = {
    name: resume.name,
    template: resume.template,
    content: resume.content,
  };
  const current = draft ?? base;
  const dirty = draft !== null || tagPending;
  const edit = (patch: Partial<Draft>) => setDraft(editDraft(base, patch));

  const blocker = useBlocker({
    shouldBlockFn: () => dirty,
    enableBeforeUnload: dirty,
    withResolver: true,
  });

  const saveButton = useRef<HTMLButtonElement>(null);
  const save = useMutation({
    mutationFn: (snapshot: Draft) =>
      isNew ? commands.createResume(snapshot) : commands.updateResume(resume.id, snapshot),
    onSuccess: async (saved, snapshot) => {
      queryClient.setQueryData(keys.resume(saved.id), saved);
      // A late response must not reopen an editor the user already left.
      if (isNew && saveButton.current) await onCreated(saved.id);
      // Keep any edits made while the save was in flight.
      setDraft((latest) => (latest === snapshot ? null : latest));
      return queryClient.invalidateQueries({ queryKey: keys.resumes, exact: true });
    },
  });

  // Exporting uses the saved resume, so pending edits are saved first.
  const exportPdf = useMutation({
    mutationFn: async (mode: "store" | "saveAs") => {
      if (isNew) return null;
      if (draft) await save.mutateAsync(draft);
      if (mode === "store") await commands.exportResumePdf(resume.id);
      else return commands.saveResumePdf(resume.id);
      return null;
    },
    onSuccess: (path, mode) => {
      if (mode === "store") toaster.success({ title: "PDF exported." });
      else if (path) toaster.success({ title: "PDF saved", description: path });
    },
    onSettled: () => {
      return isNew
        ? undefined
        : queryClient.invalidateQueries({ queryKey: keys.resume(resume.id) });
    },
  });

  const reset = useMutation({
    mutationFn: commands.profileResumeContent,
    onSuccess: (content) => {
      edit({ content });
    },
  });

  const busy = save.isPending || exportPdf.isPending;
  const [ats, setAts] = useState(false);
  const [preview, setPreview] = useState(false);
  const editorScroll = useRef(0);
  useEffect(() => {
    function shortcut(event: KeyboardEvent) {
      if (
        !(event.metaKey || event.ctrlKey) ||
        event.key.toLowerCase() !== "s" ||
        event.altKey ||
        event.shiftKey ||
        event.isComposing
      )
        return;
      event.preventDefault();
      if (document.querySelector("[aria-modal=true]") || event.repeat) return;
      // Let a pending tag commit on blur before reading the draft.
      if (
        document.activeElement instanceof HTMLElement &&
        document.activeElement.closest("[data-scope=tags-input]")
      )
        document.activeElement.blur();
      requestAnimationFrame(() => saveButton.current?.click());
    }
    window.addEventListener("keydown", shortcut);
    return () => window.removeEventListener("keydown", shortcut);
  }, []);
  function togglePreview() {
    if (!preview) editorScroll.current = window.scrollY;
    setPreview(!preview);
    requestAnimationFrame(() => window.scrollTo(0, preview ? editorScroll.current : 0));
  }

  return (
    <>
      {blocker.status === "blocked" && (
        <UnsavedChangesDialog
          open
          description={
            isNew
              ? "Discard this draft? No CV will be created."
              : "This CV has unsaved changes. Leave without saving?"
          }
          discardDraft={isNew}
          onStay={blocker.reset}
          onLeave={blocker.proceed}
        />
      )}

      <header className="sticky top-(--header-height) z-5 flex items-center justify-between gap-3 border-b border-zinc-200 bg-paper py-3">
        <div className="min-w-0 flex-1">
          <h1
            title={current.name}
            className="truncate font-serif text-xl font-semibold tracking-tight lg:text-2xl"
          >
            {current.name || "Untitled"}
          </h1>
          <span className={cn("block text-xs", dirty ? "text-amber-700" : "text-zinc-500")}>
            {dirty ? "Unsaved changes" : isNew ? "Unsaved draft" : "Saved"}
            {isNew && (
              <span className="text-zinc-600"> · Save to export a PDF or use ATS view.</span>
            )}
          </span>
        </div>
        <div className="flex shrink-0 items-center gap-2">
          <Button className="lg:hidden" onClick={togglePreview}>
            {preview ? "Edit" : "Preview"}
          </Button>
          <Button
            ref={saveButton}
            aria-keyshortcuts="Control+s Meta+s"
            title="Save (Ctrl+S)"
            disabled={(!isNew && !dirty) || !current.name.trim() || busy}
            onClick={() =>
              save.mutate(current, {
                onSuccess: () => {
                  toaster.success({ title: "CV saved." });
                },
              })
            }
            variant="primary"
          >
            {save.isPending ? "Saving…" : "Save"}
          </Button>
          <Button
            disabled={isNew || busy}
            onClick={() => exportPdf.mutate("store")}
            variant="secondary"
          >
            Export PDF
          </Button>
          <Button
            disabled={isNew || busy}
            onClick={() => exportPdf.mutate("saveAs")}
            variant="secondary"
          >
            Save PDF as…
          </Button>
        </div>
      </header>
      <output className="block text-xs empty:hidden">
        {save.isError && <span className="text-red-600">{String(save.error)}</span>}
        {exportPdf.isError && <span className="text-red-600">{String(exportPdf.error)}</span>}
        {exportPdf.isPending && <span className="text-zinc-500">Exporting…</span>}
      </output>

      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
        <div className={cn("min-w-0 flex-col gap-4 lg:flex", preview ? "hidden" : "flex")}>
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-serif text-lg font-semibold">Editor</h2>
            <Select
              label="Jump to section"
              hideLabel
              size="sm"
              className="w-44"
              value=""
              placeholder="Jump to section…"
              options={[
                "Basics",
                "Experience",
                "Projects",
                "Skills",
                "Education",
                "Certifications",
                "Languages",
                "Custom sections",
              ].map((label) => ({ label, value: label }))}
              onChange={(value) => {
                const target = document.getElementById("resume-" + value);
                // Ark restores focus to the trigger on the next animation frame.
                requestAnimationFrame(() =>
                  requestAnimationFrame(() => {
                    target?.scrollIntoView();
                    target?.focus({ preventScroll: true });
                  }),
                );
              }}
            />
          </div>
          <section aria-label="CV" className="flex flex-col gap-3 border-t border-zinc-200 pt-4">
            <div className="grid gap-3 sm:grid-cols-[minmax(0,1fr)_11rem]">
              <TextField label="Name" value={current.name} onChange={(name) => edit({ name })} />
              <TemplateSelect
                value={current.template}
                onChange={(template) => edit({ template })}
              />
            </div>
            <div className="flex items-center gap-3 text-xs">
              <ConfirmButton
                variant="ghost"
                size="xs"
                title="Replace all content with the current profile?"
                confirmLabel="Yes, reset"
                disabled={reset.isPending}
                onConfirm={() => reset.mutate()}
              >
                Reset from profile
              </ConfirmButton>
              {reset.isError && <span className="text-red-600">{String(reset.error)}</span>}
            </div>
          </section>

          <ResumeEditor
            content={current.content}
            onChange={(update) => setDraft(editDraft(base, update))}
            onTagPendingChange={setTagPending}
            profile={profile}
          />
        </div>

        <div
          className={cn(
            "min-w-0 flex-col gap-4 lg:sticky lg:top-[calc(var(--header-height)+6rem)] lg:flex lg:max-h-[calc(100vh-var(--header-height)-7rem)] lg:scroll-pane lg:pr-4",
            preview ? "flex" : "hidden",
          )}
        >
          <div className="flex min-h-8 flex-wrap items-center justify-between gap-2">
            <h2 className="font-serif text-lg font-semibold">
              {ats ? "ATS view" : "Live preview"}
            </h2>
            <Button
              className="ml-auto"
              variant="link"
              size="sm"
              title={
                ats
                  ? "Show the formatted CV"
                  : "Read text from the saved CV’s PDF. Creates an export if needed."
              }
              disabled={isNew}
              onClick={() => setAts(!ats)}
            >
              {ats ? "Live preview" : "ATS view"}
            </Button>
            {!isNew && (
              <Button
                variant="link"
                size="sm"
                onClick={() =>
                  document.getElementById("resume-exports")?.scrollIntoView({ block: "nearest" })
                }
              >
                Exports ({resume.exports.length}) <Icon name="arrowDown" />
              </Button>
            )}
          </div>
          {ats && !isNew ? (
            dirty ? (
              <p className="text-sm text-zinc-600">
                Save your changes to see the text extracted from the updated PDF.
              </p>
            ) : (
              <AtsView resume={resume} />
            )
          ) : (
            <ResumePreview content={current.content} template={current.template} />
          )}

          {!isNew && <ExportList files={resume.exports} />}
        </div>
      </div>
    </>
  );
}
