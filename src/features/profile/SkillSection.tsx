import type { Skill } from "../../bindings/Skill.ts";
import { skillLevelLabels } from "../../lib/format.ts";
import { blankToNull, pickKey } from "../../lib/lists.ts";
import { TextAreaField, TextField, Select } from "../../ui-toolkit/index.ts";
import { ItemSection } from "./ItemSection.tsx";
import { type EditorProps, PRIVATE_HINT, Meta } from "./shared.tsx";

const skillLevelOptions = Object.entries(skillLevelLabels).map(([value, label]) => ({
  value,
  label,
}));

export function SkillSection({ items }: { items: Skill[] }) {
  return (
    <ItemSection
      title="Skills"
      section="skill"
      items={items}
      blank={blankSkill}
      toItem={(v) => ({ section: "skill", ...v })}
      View={SkillView}
      Editor={SkillEditor}
    />
  );
}

const blankSkill = (): Skill => ({
  id: 0,
  name: "",
  category: "",
  level: null,
  years: null,
  lastUsed: null,
  notes: "",
});

function SkillView({ item }: { item: Skill }) {
  return (
    <p>
      <span className="font-medium">{item.name || "Unnamed"}</span>{" "}
      <Meta>
        {[
          item.category,
          item.level && skillLevelLabels[item.level],
          item.years != null && `${item.years} yr`,
          item.lastUsed && `last used ${item.lastUsed}`,
        ]
          .filter(Boolean)
          .join(" · ")}
      </Meta>
    </p>
  );
}

function SkillEditor({ value, onChange }: EditorProps<Skill>) {
  const set = (patch: Partial<Skill>) => onChange({ ...value, ...patch });
  return (
    <div className="grid gap-3 sm:grid-cols-4">
      <TextField label="Name" required value={value.name} onChange={(name) => set({ name })} />
      <TextField
        label="Category"
        hint="resume group"
        placeholder="Languages"
        value={value.category}
        onChange={(category) => set({ category })}
      />
      <Select
        label="Level"
        value={value.level ?? ""}
        onChange={(v) => set({ level: pickKey(skillLevelLabels, v) })}
        emptyLabel="—"
        options={skillLevelOptions}
      />
      <div className="grid grid-cols-2 gap-3">
        <TextField
          label="Years"
          type="number"
          value={value.years == null ? "" : String(value.years)}
          onChange={(v) =>
            set({ years: v.trim() === "" || Number.isNaN(Number(v)) ? null : Number(v) })
          }
        />
        <TextField
          label="Last used"
          placeholder="YYYY"
          value={value.lastUsed ?? ""}
          onChange={(v) => set({ lastUsed: blankToNull(v) })}
        />
      </div>
      <TextAreaField
        className="sm:col-span-4"
        label="Notes"
        hint={PRIVATE_HINT}
        tinted
        value={value.notes}
        onChange={(notes) => set({ notes })}
      />
    </div>
  );
}
