import type { Link } from "../../bindings/Link.ts";
import { SortableListEditor, TextField } from "../../ui-toolkit/index.ts";

/** Labelled URLs on a profile or resume. */
export function LinksEditor({
  value,
  onChange,
}: {
  value: Link[];
  onChange: (value: Link[]) => void;
}) {
  return (
    <SortableListEditor
      legend="Links"
      items={value}
      onChange={onChange}
      blank={() => ({ label: "", url: "" })}
      addLabel="+ Add link"
      noun="link"
      movable={false}
      rowClassName="flex items-end gap-2"
      controlsClassName="flex items-center pb-2"
      renderRow={(link, index, update) => (
        <>
          <TextField
            label={`Link ${index + 1} label`}
            hideLabel
            className="w-1/4 max-w-40"
            placeholder="GitHub"
            value={link.label}
            onChange={(label) => update({ ...link, label })}
          />
          <TextField
            label={`Link ${index + 1} URL`}
            hideLabel
            className="flex-1"
            placeholder="https://"
            value={link.url}
            onChange={(url) => update({ ...link, url })}
          />
        </>
      )}
    />
  );
}
