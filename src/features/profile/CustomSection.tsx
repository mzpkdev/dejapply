import type { CustomSection } from "../../bindings/CustomSection.ts";
import { blankToNull } from "../../lib/lists.ts";
import {
  Button,
  RowControls,
  TextAreaField,
  TextField,
  moveItem,
  removeAt,
  replaceAt,
} from "../../ui-toolkit/index.ts";
import { ItemSection } from "./ItemSection.tsx";
import { type EditorProps, PRIVATE_HINT, Meta } from "./shared.tsx";

export function CustomSections({ items }: { items: CustomSection[] }) {
  return (
    <ItemSection
      title="Custom sections"
      section="customSection"
      items={items}
      blank={() => ({ id: 0, title: "", items: [] })}
      toItem={(value) => ({ section: "customSection", ...value })}
      View={CustomSectionView}
      Editor={CustomSectionEditor}
    />
  );
}

function CustomSectionView({ item }: { item: CustomSection }) {
  return (
    <>
      <p className="font-medium">{item.title}</p>
      <ul>
        {item.items.map((entry, index) => (
          <li key={index}>
            {entry.title}{" "}
            <Meta>{[entry.subtitle, entry.date, entry.url].filter(Boolean).join(" · ")}</Meta>
          </li>
        ))}
      </ul>
    </>
  );
}

function CustomSectionEditor({ value, onChange }: EditorProps<CustomSection>) {
  const set = (patch: Partial<CustomSection>) => onChange({ ...value, ...patch });
  return (
    <div className="flex flex-col gap-3">
      <TextField
        label="Section title"
        required
        value={value.title}
        onChange={(title) => set({ title })}
      />
      {value.items.map((item, index) => {
        const edit = (patch: Partial<typeof item>) =>
          set({ items: replaceAt(value.items, index, { ...item, ...patch }) });
        return (
          <fieldset key={index} className="grid gap-3 border-t border-zinc-200 pt-3 sm:grid-cols-2">
            <legend className="text-sm">Entry {index + 1}</legend>
            <TextField
              label="Title"
              required
              value={item.title}
              onChange={(title) => edit({ title })}
            />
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
            <TextAreaField
              className="sm:col-span-2"
              label="Details"
              hint={PRIVATE_HINT}
              tinted
              value={item.details}
              onChange={(details) => edit({ details })}
            />
            <RowControls
              index={index}
              count={value.items.length}
              onMove={(to) => set({ items: moveItem(value.items, index, to) })}
              onDelete={() => set({ items: removeAt(value.items, index) })}
            />
          </fieldset>
        );
      })}
      <Button
        variant="secondary"
        onClick={() =>
          set({
            items: [
              ...value.items,
              { title: "", subtitle: "", date: null, url: null, details: "" },
            ],
          })
        }
      >
        Add entry
      </Button>
    </div>
  );
}
