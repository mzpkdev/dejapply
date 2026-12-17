import type { ResumeCustomSection } from "../../bindings/ResumeCustomSection.ts";
import { blankToNull } from "../../lib/lists.ts";
import {
  Button,
  RowControls,
  TextField,
  moveItem,
  removeAt,
  replaceAt,
} from "../../ui-toolkit/index.ts";
import type { EditorProps } from "./EntrySection.tsx";

export function CustomSectionEditor({ value, onChange }: EditorProps<ResumeCustomSection>) {
  return (
    <div className="flex flex-col gap-3">
      <TextField
        label="Section title"
        value={value.title}
        onChange={(title) => onChange({ title })}
      />
      {value.items.map((item, index) => {
        const edit = (patch: Partial<typeof item>) =>
          onChange({ items: replaceAt(value.items, index, { ...item, ...patch }) });
        return (
          <fieldset key={index} className="grid gap-3 border-t border-zinc-200 pt-3 sm:grid-cols-2">
            <legend className="text-sm">Entry {index + 1}</legend>
            <TextField label="Title" value={item.title} onChange={(title) => edit({ title })} />
            <TextField
              label="Subtitle"
              value={item.subtitle}
              onChange={(subtitle) => edit({ subtitle })}
            />
            <TextField
              label="Date"
              hint="year or date range"
              value={item.date ?? ""}
              onChange={(date) => edit({ date: blankToNull(date) })}
            />
            <TextField
              label="URL"
              value={item.url ?? ""}
              onChange={(url) => edit({ url: blankToNull(url) })}
            />
            <RowControls
              index={index}
              count={value.items.length}
              onMove={(to) => onChange({ items: moveItem(value.items, index, to) })}
              onDelete={() => onChange({ items: removeAt(value.items, index) })}
            />
          </fieldset>
        );
      })}
      <Button
        variant="secondary"
        onClick={() =>
          onChange({ items: [...value.items, { title: "", subtitle: "", date: null, url: null }] })
        }
      >
        Add entry
      </Button>
    </div>
  );
}
