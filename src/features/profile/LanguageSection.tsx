import type { LanguageSkill } from "../../bindings/LanguageSkill.ts";
import { TextField } from "../../ui-toolkit/index.ts";
import { ItemSection } from "./ItemSection.tsx";
import { type EditorProps, Meta } from "./shared.tsx";

export function LanguageSection({ items }: { items: LanguageSkill[] }) {
  return (
    <ItemSection
      title="Languages"
      section="language"
      items={items}
      blank={blankLanguage}
      toItem={(v) => ({ section: "language", ...v })}
      View={LanguageView}
      Editor={LanguageEditor}
    />
  );
}

const blankLanguage = (): LanguageSkill => ({ id: 0, language: "", level: "" });

function LanguageView({ item }: { item: LanguageSkill }) {
  return (
    <p>
      <span className="font-medium">{item.language || "Unnamed"}</span> <Meta>{item.level}</Meta>
    </p>
  );
}

function LanguageEditor({ value, onChange }: EditorProps<LanguageSkill>) {
  return (
    <div className="grid gap-3 sm:grid-cols-2">
      <TextField
        label="Language"
        required
        value={value.language}
        onChange={(language) => onChange({ ...value, language })}
      />
      <TextField
        label="Level"
        placeholder="Native, C1"
        value={value.level}
        onChange={(level) => onChange({ ...value, level })}
      />
    </div>
  );
}
