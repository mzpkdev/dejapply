import { SegmentGroup } from "@ark-ui/react/segment-group";

export type ChipOption = { value: string; label: string; count?: number };

/** A single-choice group of pill buttons, for filters. Always has one chip selected. */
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
      className="flex flex-wrap gap-1"
    >
      <SegmentGroup.Label className="sr-only">{label}</SegmentGroup.Label>
      {options.map((option) => (
        <SegmentGroup.Item
          key={option.value}
          value={option.value}
          className="cursor-pointer rounded-full px-1.5 py-1.5 text-xs font-medium text-zinc-600 hover:bg-zinc-100 has-focus-visible:outline-2 has-focus-visible:outline-zinc-400 data-[state=checked]:bg-action data-[state=checked]:text-white data-[state=checked]:hover:bg-action md:px-2.5"
        >
          <SegmentGroup.ItemText>
            {option.label}
            {option.count !== undefined && (
              <span className="ml-1.5 tabular-nums opacity-80">{option.count}</span>
            )}
          </SegmentGroup.ItemText>
          <SegmentGroup.ItemControl />
          <SegmentGroup.ItemHiddenInput />
        </SegmentGroup.Item>
      ))}
    </SegmentGroup.Root>
  );
}
