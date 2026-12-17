import { SortableListEditor, TextAreaField } from "../../ui-toolkit/index.ts";

export function BulletsEditor({
  value,
  onChange,
}: {
  value: string[];
  onChange: (value: string[]) => void;
}) {
  return (
    <SortableListEditor
      legend="Bullets"
      items={value}
      onChange={onChange}
      blank={() => ""}
      addLabel="+ Add bullet"
      noun="bullet"
      renderRow={(bullet, index, update) => (
        <TextAreaField
          label={`Bullet ${index + 1}`}
          hideLabel
          className="flex-1"
          value={bullet}
          onChange={update}
        />
      )}
    />
  );
}
