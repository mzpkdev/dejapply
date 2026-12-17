import type { Resume } from "../../bindings/Resume.ts";
import type { ResumeContent } from "../../bindings/ResumeContent.ts";

export type Draft = Pick<Resume, "name" | "template" | "content">;
export type ContentEdit = (content: ResumeContent) => ResumeContent;

// React can batch edits. Compose against the latest draft, falling back to the saved
// values only for the first edit.
export function editDraft(base: Draft, change: Partial<Draft> | ContentEdit) {
  return (draft: Draft | null): Draft => {
    const latest = draft ?? base;
    return typeof change === "function"
      ? { ...latest, content: change(latest.content) }
      : { ...latest, ...change };
  };
}

export function editBasics(patch: Partial<ResumeContent["basics"]>): ContentEdit {
  return (content) => ({ ...content, basics: { ...content.basics, ...patch } });
}
