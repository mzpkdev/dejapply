import type { Education } from "../../bindings/Education.ts";
import { formatRange } from "../../lib/format.ts";
import { blankToNull } from "../../lib/lists.ts";
import { TextAreaField, TextField } from "../../ui-toolkit/index.ts";
import { ItemSection } from "./ItemSection.tsx";
import { type EditorProps, DATE_HINT, Meta } from "./shared.tsx";

export function EducationSection({ items }: { items: Education[] }) {
  return (
    <ItemSection
      title="Education"
      section="education"
      items={items}
      blank={blankEducation}
      toItem={(v) => ({ section: "education", ...v })}
      View={EducationView}
      Editor={EducationEditor}
    />
  );
}

const blankEducation = (): Education => ({
  id: 0,
  institution: "",
  degree: "",
  field: "",
  start: null,
  end: null,
  details: "",
});

function EducationView({ item }: { item: Education }) {
  return (
    <p>
      <span className="font-medium">{item.institution || "Unnamed"}</span>{" "}
      <Meta>
        {[[item.degree, item.field].filter(Boolean).join(" "), formatRange(item.start, item.end)]
          .filter(Boolean)
          .join(" · ")}
      </Meta>
    </p>
  );
}

function EducationEditor({ value, onChange }: EditorProps<Education>) {
  const set = (patch: Partial<Education>) => onChange({ ...value, ...patch });
  return (
    <div className="grid gap-3 sm:grid-cols-2">
      <TextField
        className="sm:col-span-2"
        label="Institution"
        required
        value={value.institution}
        onChange={(institution) => set({ institution })}
      />
      <TextField
        label="Degree"
        placeholder="MSc"
        value={value.degree}
        onChange={(degree) => set({ degree })}
      />
      <TextField label="Field" value={value.field} onChange={(field) => set({ field })} />
      <TextField
        label="Start"
        hint={DATE_HINT}
        value={value.start ?? ""}
        onChange={(v) => set({ start: blankToNull(v) })}
      />
      <TextField
        label="End"
        hint={DATE_HINT}
        value={value.end ?? ""}
        onChange={(v) => set({ end: blankToNull(v) })}
      />
      <TextAreaField
        className="sm:col-span-2"
        label="Details"
        hint="thesis, honours, courses"
        value={value.details}
        onChange={(details) => set({ details })}
      />
    </div>
  );
}
