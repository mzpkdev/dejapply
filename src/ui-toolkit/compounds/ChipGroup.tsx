import { SegmentGroup } from "@ark-ui/react/segment-group";

export type ChipOption = { value: string; label: string; count?: number };

/** Single-choice filters with a persistent selection. */
export function ChipGroup({
  label,
  options,
  value,
  onChange,
}: {
  /** Accessible name of the group; not shown. */
  label: string;
  options: readonly ChipOption[];
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <SegmentGroup.Root
      value={value}
      onValueChange={(details) => {
        if (details.value !== null) onChange(details.value);
      }}
      className="flex flex-wrap justify-between gap-x-2 border-b border-zinc-200 min-[981px]:justify-start min-[981px]:gap-x-[min(2.4vw,36px)]"
    >
      <SegmentGroup.Label className="sr-only">{label}</SegmentGroup.Label>
      {options.map((option) => (
        <SegmentGroup.Item
          key={option.value}
          value={option.value}
          className="tab-link h-11 cursor-pointer has-focus-visible:outline-2 has-focus-visible:outline-accent max-[980px]:text-xs [@media(max-height:650px)]:h-[38px]"
        >
          <SegmentGroup.ItemText>
            {option.label}
            {option.count !== undefined && (
              <span className="ml-1.5 text-xs font-normal tabular-nums max-[825px]:sr-only">
                {option.count}
              </span>
            )}
          </SegmentGroup.ItemText>
          <SegmentGroup.ItemControl />
          <SegmentGroup.ItemHiddenInput />
        </SegmentGroup.Item>
      ))}
    </SegmentGroup.Root>
  );
}
