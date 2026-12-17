import type { ResumeContent } from "../../bindings/ResumeContent.ts";
import { formatRange } from "../../lib/format.ts";
import { TextField, TextAreaField } from "../../ui-toolkit/index.ts";
import { LinksEditor } from "../shared/LinksEditor.tsx";
import { CustomSectionEditor } from "./CustomSectionEditor.tsx";
import { editBasics, type ContentEdit } from "./draft.ts";
import {
  ExperienceEditor,
  ProjectEditor,
  SkillGroupEditor,
  EducationEditor,
  CertificationEditor,
  LanguageEditor,
} from "./EntryEditors.tsx";
import { EntrySection } from "./EntrySection.tsx";

/** Edits everything a resume prints. Controlled: the parent owns the content. */
export function ResumeEditor({
  content,
  onChange,
  onTagPendingChange,
  profile,
}: {
  content: ResumeContent;
  onChange: (update: ContentEdit) => void;
  onTagPendingChange: (pending: boolean) => void;
  /** Profile content that "Add from profile" picks from. */
  profile: ResumeContent | undefined;
}) {
  function editSection<K extends keyof ResumeContent>(key: K) {
    return (update: (items: ResumeContent[K]) => ResumeContent[K]) =>
      onChange((latest) => ({ ...latest, [key]: update(latest[key]) }));
  }
  const b = content.basics;
  const setBasics = (patch: Partial<typeof b>) => onChange(editBasics(patch));

  return (
    <div className="flex flex-col gap-5">
      <section
        id="resume-Basics"
        tabIndex={-1}
        aria-label="Basics"
        className="flex scroll-mt-24 flex-col gap-3 border-t border-zinc-200 pt-4"
      >
        <h3 className="text-sm font-semibold tracking-tight">Basics</h3>
        <div className="grid gap-4 sm:grid-cols-2">
          <TextField label="Name" value={b.name} onChange={(name) => setBasics({ name })} />
          <TextField
            label="Headline"
            value={b.headline}
            onChange={(headline) => setBasics({ headline })}
          />
          <TextField label="Email" value={b.email} onChange={(email) => setBasics({ email })} />
          <TextField label="Phone" value={b.phone} onChange={(phone) => setBasics({ phone })} />
          <TextField
            className="sm:col-span-2"
            label="Location"
            value={b.location}
            onChange={(location) => setBasics({ location })}
          />
        </div>
        <LinksEditor value={b.links} onChange={(links) => setBasics({ links })} />
        <TextAreaField
          label="Summary"
          rows={4}
          value={b.summary}
          onChange={(summary) => setBasics({ summary })}
        />
        <TextAreaField
          label="Footer note"
          hint="printable, e.g. a consent clause"
          rows={3}
          value={b.footerNote}
          onChange={(footerNote) => setBasics({ footerNote })}
        />
      </section>
      <EntrySection
        title="Experience"
        items={content.experience}
        onChange={editSection("experience")}
        onTagPendingChange={onTagPendingChange}
        blank={() => ({
          company: "",
          title: "",
          location: "",
          start: "",
          end: null,
          summary: "",
          bullets: [],
          technologies: [],
        })}
        label={(e) =>
          [e.title, e.company && `at ${e.company}`, formatRange(e.start, e.end)]
            .filter(Boolean)
            .join(" · ")
        }
        Editor={ExperienceEditor}
        fromProfile={profile?.experience ?? []}
      />
      <EntrySection
        title="Projects"
        items={content.projects}
        onChange={editSection("projects")}
        onTagPendingChange={onTagPendingChange}
        blank={() => ({
          name: "",
          role: "",
          url: null,
          summary: "",
          bullets: [],
          technologies: [],
        })}
        label={(p) => [p.name, p.role].filter(Boolean).join(" · ")}
        Editor={ProjectEditor}
        fromProfile={profile?.projects ?? []}
      />
      <EntrySection
        title="Skills"
        items={content.skills}
        onChange={editSection("skills")}
        onTagPendingChange={onTagPendingChange}
        blank={() => ({ category: "", skills: [] })}
        label={(g) => [g.category, g.skills.join(", ")].filter(Boolean).join(": ")}
        Editor={SkillGroupEditor}
        fromProfile={profile?.skills ?? []}
      />
      <EntrySection
        title="Education"
        items={content.education}
        onChange={editSection("education")}
        blank={() => ({
          institution: "",
          degree: "",
          field: "",
          start: null,
          end: null,
          details: "",
        })}
        label={(e) =>
          [e.institution, [e.degree, e.field].filter(Boolean).join(" ")].filter(Boolean).join(" · ")
        }
        Editor={EducationEditor}
        fromProfile={profile?.education ?? []}
      />
      <EntrySection
        title="Certifications"
        items={content.certifications}
        onChange={editSection("certifications")}
        blank={() => ({ name: "", issuer: "", issued: null, url: null })}
        label={(c) => [c.name, c.issuer].filter(Boolean).join(" · ")}
        Editor={CertificationEditor}
        fromProfile={profile?.certifications ?? []}
      />
      <EntrySection
        title="Languages"
        items={content.languages}
        onChange={editSection("languages")}
        blank={() => ({ language: "", level: "" })}
        label={(l) => [l.language, l.level].filter(Boolean).join(" · ")}
        Editor={LanguageEditor}
        fromProfile={profile?.languages ?? []}
      />
      <EntrySection
        title="Custom sections"
        items={content.customSections}
        onChange={editSection("customSections")}
        blank={() => ({ title: "", items: [] })}
        label={(section) => section.title}
        Editor={CustomSectionEditor}
        fromProfile={profile?.customSections ?? []}
      />
    </div>
  );
}
