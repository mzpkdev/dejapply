import type { Experience } from "../../bindings/Experience.ts";
import { contractLabels, formatRange, workModeLabels } from "../../lib/format.ts";
import { blankToNull, pickKey } from "../../lib/lists.ts";
import { TextAreaField, TextField, TagsField, Select } from "../../ui-toolkit/index.ts";
import { HighlightsEditor } from "./HighlightsEditor.tsx";
import { ItemSection } from "./ItemSection.tsx";
import { type EditorProps, DATE_HINT, PRIVATE_HINT, Meta, Highlights, Tags } from "./shared.tsx";

const workModeOptions = Object.entries(workModeLabels).map(([value, label]) => ({ value, label }));

const contractOptions = Object.entries(contractLabels).map(([value, label]) => ({ value, label }));

export function ExperienceSection({ items }: { items: Experience[] }) {
  return (
    <ItemSection
      title="Experience"
      section="experience"
      items={items}
      blank={blankExperience}
      toItem={(v) => ({ section: "experience", ...v })}
      View={ExperienceView}
      Editor={ExperienceEditor}
    />
  );
}

const blankExperience = (): Experience => ({
  id: 0,
  company: "",
  title: "",
  location: "",
  workMode: null,
  contract: null,
  start: "",
  end: null,
  summary: "",
  details: "",
  highlights: [],
  technologies: [],
});

function ExperienceView({ item }: { item: Experience }) {
  return (
    <>
      <p>
        <span className="font-medium">{item.title || "Untitled"}</span>{" "}
        <Meta>
          at {item.company} · {formatRange(item.start, item.end)}
          {item.location && ` · ${item.location}`}
          {item.workMode && ` · ${workModeLabels[item.workMode]}`}
          {item.contract && ` · ${contractLabels[item.contract]}`}
        </Meta>
      </p>
      {item.summary && <p className="text-zinc-700">{item.summary}</p>}
      <Highlights items={item.highlights} />
      <Tags items={item.technologies} />
    </>
  );
}

function ExperienceEditor({ value, onChange }: EditorProps<Experience>) {
  const set = (patch: Partial<Experience>) => onChange({ ...value, ...patch });
  return (
    <div className="grid gap-3 sm:grid-cols-2">
      <TextField
        label="Company"
        required
        value={value.company}
        onChange={(company) => set({ company })}
      />
      <TextField label="Title" required value={value.title} onChange={(title) => set({ title })} />
      <TextField
        label="Location"
        value={value.location}
        onChange={(location) => set({ location })}
      />
      <div className="grid grid-cols-2 gap-3">
        <Select
          label="Work mode"
          value={value.workMode ?? ""}
          onChange={(v) => set({ workMode: pickKey(workModeLabels, v) })}
          emptyLabel="—"
          options={workModeOptions}
        />
        <Select
          label="Contract"
          value={value.contract ?? ""}
          onChange={(v) => set({ contract: pickKey(contractLabels, v) })}
          emptyLabel="—"
          options={contractOptions}
        />
      </div>
      <TextField
        label="Start"
        hint={DATE_HINT}
        placeholder="2021-03"
        value={value.start}
        onChange={(start) => set({ start })}
      />
      <TextField
        label="End"
        hint="empty = current"
        placeholder="2023-08"
        value={value.end ?? ""}
        onChange={(end) => set({ end: blankToNull(end) })}
      />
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
