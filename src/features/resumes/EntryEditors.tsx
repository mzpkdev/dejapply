import type { ResumeCertification } from "../../bindings/ResumeCertification.ts";
import type { ResumeEducation } from "../../bindings/ResumeEducation.ts";
import type { ResumeExperience } from "../../bindings/ResumeExperience.ts";
import type { ResumeLanguage } from "../../bindings/ResumeLanguage.ts";
import type { ResumeProject } from "../../bindings/ResumeProject.ts";
import type { SkillGroup } from "../../bindings/SkillGroup.ts";
import { blankToNull } from "../../lib/lists.ts";
import { TagsField, TextField, TextAreaField } from "../../ui-toolkit/index.ts";
import { BulletsEditor } from "./BulletsEditor.tsx";
import type { EditorProps } from "./EntrySection.tsx";

const grid = "grid gap-3 sm:grid-cols-2";

export function ExperienceEditor({
  value,
  onChange,
  onTagPendingChange,
}: EditorProps<ResumeExperience>) {
  return (
    <div className={grid}>
      <TextField
        label="Company"
        value={value.company}
        onChange={(company) => onChange({ company })}
      />
      <TextField label="Title" value={value.title} onChange={(title) => onChange({ title })} />
      <TextField
        label="Location"
        value={value.location}
        onChange={(location) => onChange({ location })}
      />
      <div className="grid grid-cols-2 gap-3">
        <TextField
          label="Start"
          placeholder="2021-03"
          value={value.start}
          onChange={(start) => onChange({ start })}
        />
        <TextField
          label="End"
          hint="empty = present"
          value={value.end ?? ""}
          onChange={(end) => onChange({ end: blankToNull(end) })}
        />
      </div>
      <TextAreaField
        className="sm:col-span-2"
        label="Summary"
        value={value.summary}
        onChange={(summary) => onChange({ summary })}
      />
      <div className="sm:col-span-2">
        <BulletsEditor value={value.bullets} onChange={(bullets) => onChange({ bullets })} />
      </div>
      <TagsField
        onPendingChange={onTagPendingChange}
        className="sm:col-span-2"
        label="Technologies"
        value={value.technologies}
        onChange={(technologies) => onChange({ technologies })}
      />
    </div>
  );
}

export function ProjectEditor({ value, onChange, onTagPendingChange }: EditorProps<ResumeProject>) {
  return (
    <div className={grid}>
      <TextField label="Name" value={value.name} onChange={(name) => onChange({ name })} />
      <TextField label="Role" value={value.role} onChange={(role) => onChange({ role })} />
      <TextField
        className="sm:col-span-2"
        label="URL"
        value={value.url ?? ""}
        onChange={(url) => onChange({ url: blankToNull(url) })}
      />
      <TextAreaField
        className="sm:col-span-2"
        label="Summary"
        value={value.summary}
        onChange={(summary) => onChange({ summary })}
      />
      <div className="sm:col-span-2">
        <BulletsEditor value={value.bullets} onChange={(bullets) => onChange({ bullets })} />
      </div>
      <TagsField
        onPendingChange={onTagPendingChange}
        className="sm:col-span-2"
        label="Technologies"
        value={value.technologies}
        onChange={(technologies) => onChange({ technologies })}
      />
    </div>
  );
}

export function SkillGroupEditor({ value, onChange, onTagPendingChange }: EditorProps<SkillGroup>) {
  return (
    <div className={grid}>
      <TextField
        label="Category"
        value={value.category}
        onChange={(category) => onChange({ category })}
      />
      <TagsField
        onPendingChange={onTagPendingChange}
        label="Skills"
        value={value.skills}
        onChange={(skills) => onChange({ skills })}
      />
    </div>
  );
}

export function EducationEditor({ value, onChange }: EditorProps<ResumeEducation>) {
  return (
    <div className={grid}>
      <TextField
        className="sm:col-span-2"
        label="Institution"
        value={value.institution}
        onChange={(institution) => onChange({ institution })}
      />
      <TextField label="Degree" value={value.degree} onChange={(degree) => onChange({ degree })} />
      <TextField label="Field" value={value.field} onChange={(field) => onChange({ field })} />
      <TextField
        label="Start"
        placeholder="YYYY or YYYY-MM"
        value={value.start ?? ""}
        onChange={(v) => onChange({ start: blankToNull(v) })}
      />
      <TextField
        label="End"
        value={value.end ?? ""}
        onChange={(v) => onChange({ end: blankToNull(v) })}
      />
      <TextAreaField
        className="sm:col-span-2"
        label="Details"
        value={value.details}
        onChange={(details) => onChange({ details })}
      />
    </div>
  );
}

export function CertificationEditor({ value, onChange }: EditorProps<ResumeCertification>) {
  return (
    <div className={grid}>
      <TextField label="Name" value={value.name} onChange={(name) => onChange({ name })} />
      <TextField label="Issuer" value={value.issuer} onChange={(issuer) => onChange({ issuer })} />
      <TextField
        label="Issued"
        value={value.issued ?? ""}
        onChange={(v) => onChange({ issued: blankToNull(v) })}
      />
      <TextField
        label="URL"
        value={value.url ?? ""}
        onChange={(v) => onChange({ url: blankToNull(v) })}
      />
    </div>
  );
}

export function LanguageEditor({ value, onChange }: EditorProps<ResumeLanguage>) {
  return (
    <div className={grid}>
      <TextField
        label="Language"
        value={value.language}
        onChange={(language) => onChange({ language })}
      />
      <TextField label="Level" value={value.level} onChange={(level) => onChange({ level })} />
    </div>
  );
}
