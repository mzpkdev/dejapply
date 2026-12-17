import type { Project } from "../../bindings/Project.ts";
import { formatRange } from "../../lib/format.ts";
import { blankToNull } from "../../lib/lists.ts";
import { TextAreaField, TextField, TagsField } from "../../ui-toolkit/index.ts";
import { HighlightsEditor } from "./HighlightsEditor.tsx";
import { ItemSection } from "./ItemSection.tsx";
import { type EditorProps, DATE_HINT, PRIVATE_HINT, Meta, Highlights, Tags } from "./shared.tsx";

export function ProjectSection({ items }: { items: Project[] }) {
  return (
    <ItemSection
      title="Projects"
      section="project"
      items={items}
      blank={blankProject}
      toItem={(v) => ({ section: "project", ...v })}
      View={ProjectView}
      Editor={ProjectEditor}
    />
  );
}

const blankProject = (): Project => ({
  id: 0,
  name: "",
  role: "",
  url: null,
  start: null,
  end: null,
  summary: "",
  details: "",
  highlights: [],
  technologies: [],
});

function ProjectView({ item }: { item: Project }) {
  const range = formatRange(item.start, item.end);
  return (
    <>
      <p>
        <span className="font-medium">{item.name || "Untitled"}</span>{" "}
        <Meta>{[item.role, range, item.url].filter(Boolean).join(" · ")}</Meta>
      </p>
      {item.summary && <p className="text-zinc-700">{item.summary}</p>}
      <Highlights items={item.highlights} />
      <Tags items={item.technologies} />
    </>
  );
}

function ProjectEditor({ value, onChange }: EditorProps<Project>) {
  const set = (patch: Partial<Project>) => onChange({ ...value, ...patch });
  return (
    <div className="grid gap-3 sm:grid-cols-2">
      <TextField label="Name" required value={value.name} onChange={(name) => set({ name })} />
      <TextField label="Role" value={value.role} onChange={(role) => set({ role })} />
      <TextField
        label="URL"
        placeholder="https://"
        value={value.url ?? ""}
        onChange={(url) => set({ url: blankToNull(url) })}
      />
      <div className="grid grid-cols-2 gap-3">
        <TextField
          label="Start"
          hint={DATE_HINT}
          placeholder="2022"
          value={value.start ?? ""}
          onChange={(start) => set({ start: blankToNull(start) })}
        />
        <TextField
          label="End"
          hint="empty = ongoing"
          placeholder="2023-05"
          value={value.end ?? ""}
          onChange={(end) => set({ end: blankToNull(end) })}
        />
      </div>
      <TextAreaField
        className="sm:col-span-2"
        label="Summary"
        hint="printable"
        value={value.summary}
        onChange={(summary) => set({ summary })}
      />
      <TextAreaField
        className="sm:col-span-2"
        label="Details"
        hint={PRIVATE_HINT}
        tinted
        rows={4}
        value={value.details}
        onChange={(details) => set({ details })}
      />
      <div className="sm:col-span-2">
        <HighlightsEditor value={value.highlights} onChange={(highlights) => set({ highlights })} />
      </div>
      <TagsField
        className="sm:col-span-2"
        label="Technologies"
        value={value.technologies}
        onChange={(technologies) => set({ technologies })}
      />
    </div>
  );
}
