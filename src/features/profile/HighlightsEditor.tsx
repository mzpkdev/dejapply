import type { Highlight } from "../../bindings/Highlight.ts";
import { SortableListEditor, TextAreaField } from "../../ui-toolkit/index.ts";
import { PRIVATE_HINT, type EditorProps } from "./shared.tsx";

export function HighlightsEditor({ value, onChange }: EditorProps<Highlight[]>) {
  return (
    <SortableListEditor
      legend="Highlights"
      items={value}
      onChange={onChange}
      blank={() => ({ bullet: "", details: "" })}
      addLabel="+ Add highlight"
      noun="highlight"
      rowClassName="flex gap-2 rounded-md border border-zinc-200 p-2"
      renderRow={(highlight, index, update) => (
        <div className="flex flex-1 flex-col gap-2">
          <TextAreaField
            label={`Bullet ${index + 1}`}
            hint="printable line"
            value={highlight.bullet}
            onChange={(bullet) => update({ ...highlight, bullet })}
          />
          <TextAreaField
            label={`Details ${index + 1}`}
            hint={PRIVATE_HINT}
            tinted
            rows={3}
            value={highlight.details}
            onChange={(details) => update({ ...highlight, details })}
          />
        </div>
      )}
    />
  );
}
