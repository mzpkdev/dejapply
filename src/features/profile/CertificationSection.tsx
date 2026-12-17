import type { Certification } from "../../bindings/Certification.ts";
import { blankToNull } from "../../lib/lists.ts";
import { TextAreaField, TextField } from "../../ui-toolkit/index.ts";
import { ItemSection } from "./ItemSection.tsx";
import { type EditorProps, DATE_HINT, PRIVATE_HINT, Meta } from "./shared.tsx";

export function CertificationSection({ items }: { items: Certification[] }) {
  return (
    <ItemSection
      title="Certifications"
      section="certification"
      items={items}
      blank={blankCertification}
      toItem={(v) => ({ section: "certification", ...v })}
      View={CertificationView}
      Editor={CertificationEditor}
    />
  );
}

const blankCertification = (): Certification => ({
  id: 0,
  name: "",
  issuer: "",
  issued: null,
  url: null,
  details: "",
});

function CertificationView({ item }: { item: Certification }) {
  return (
    <p>
      <span className="font-medium">{item.name || "Unnamed"}</span>{" "}
      <Meta>{[item.issuer, item.issued].filter(Boolean).join(" · ")}</Meta>
    </p>
  );
}

function CertificationEditor({ value, onChange }: EditorProps<Certification>) {
  const set = (patch: Partial<Certification>) => onChange({ ...value, ...patch });
  return (
    <div className="grid gap-3 sm:grid-cols-2">
      <TextField label="Name" required value={value.name} onChange={(name) => set({ name })} />
      <TextField label="Issuer" value={value.issuer} onChange={(issuer) => set({ issuer })} />
      <TextField
        label="Issued"
        hint={DATE_HINT}
        value={value.issued ?? ""}
        onChange={(v) => set({ issued: blankToNull(v) })}
      />
      <TextField
        label="URL"
        placeholder="https://"
        value={value.url ?? ""}
        onChange={(v) => set({ url: blankToNull(v) })}
      />
      <TextAreaField
        className="sm:col-span-2"
        label="Details"
        hint={PRIVATE_HINT}
        tinted
        value={value.details}
        onChange={(details) => set({ details })}
      />
    </div>
  );
}
