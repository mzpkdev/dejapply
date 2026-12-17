import { TagsInput } from "@ark-ui/react/tags-input";

import { cn } from "../cn.ts";

/** A labelled list-of-strings input: type a value and press Enter or a comma to add a tag. */
export function TagsField({
  label,
  hint,
  className,
  value,
  onChange,
  onPendingChange,
  placeholder,
}: {
  label: string;
  hint?: string;
  className?: string;
  value: string[];
  onChange: (value: string[]) => void;
  /** Text being typed before it becomes a tag. */
  onPendingChange?: (pending: boolean) => void;
  placeholder?: string;
}) {
  return (
    <TagsInput.Root
      value={value}
      onValueChange={(details) => onChange(details.value)}
      onInputValueChange={({ inputValue }) => onPendingChange?.(inputValue.trim() !== "")}
      delimiter=","
      allowDuplicates
      addOnPaste
      blurBehavior="add"
      className={cn("flex min-w-0 flex-col gap-1", className)}
    >
      <TagsInput.Label className="text-xs font-medium text-zinc-600">
        {label} {hint && <span className="font-normal text-zinc-400">{hint}</span>}
      </TagsInput.Label>
      <TagsInput.Control className="flex w-full flex-wrap items-center gap-1 rounded-md border border-zinc-300 bg-surface px-1.5 py-1 text-sm shadow-xs focus-within:border-zinc-500 data-focus:border-zinc-500 data-invalid:border-rose-500">
        <TagsInput.Context>
          {(api) =>
            api.value.map((tag, index) => (
              <TagsInput.Item key={`${tag}-${index}`} index={index} value={tag}>
                <TagsInput.ItemPreview className="flex items-center gap-1 rounded bg-zinc-100 py-0.5 pr-1 pl-2 text-xs text-zinc-800 data-highlighted:bg-zinc-200 data-[state=editing]:hidden">
                  <TagsInput.ItemText>{tag}</TagsInput.ItemText>
                  <TagsInput.ItemDeleteTrigger
                    aria-label={`Remove ${tag}`}
                    className="rounded px-1 text-zinc-500 hover:text-zinc-900"
                  >
                    ✕
                  </TagsInput.ItemDeleteTrigger>
                </TagsInput.ItemPreview>
                <TagsInput.ItemInput
                  onInput={(event) => onPendingChange?.(event.currentTarget.value !== tag)}
                  onBlur={() => onPendingChange?.(false)}
                  className="w-24 rounded border border-zinc-300 px-1 py-0.5 text-xs focus:outline-none"
                />
              </TagsInput.Item>
            ))
          }
        </TagsInput.Context>
        <TagsInput.Input
          placeholder={placeholder ?? "Add and press Enter"}
          className="min-w-24 flex-1 bg-transparent px-1 py-0.5 text-sm focus:outline-none"
        />
      </TagsInput.Control>
      <TagsInput.HiddenInput />
    </TagsInput.Root>
  );
}
