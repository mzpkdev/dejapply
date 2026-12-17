import { useQuery } from "@tanstack/react-query";

import { commands, keys } from "../../lib/commands.ts";
import { Select } from "../../ui-toolkit/index.ts";

export function TemplateSelect({
  value,
  onChange,
  defaultOption,
  className,
}: {
  value: string;
  onChange: (value: string) => void;
  defaultOption?: boolean;
  className?: string;
}) {
  const templates = useQuery({ queryKey: keys.templates, queryFn: commands.listTemplates });
  const options = templates.data?.map(({ name }) => ({ value: name, label: name })) ?? [];
  // Keep the stored name visible while loading or if a custom template was removed.
  if (value && !options.some((option) => option.value === value)) {
    options.push({ value, label: value });
  }
  return (
    <Select
      label="Template"
      className={className}
      value={value}
      onChange={onChange}
      options={options}
      emptyLabel={defaultOption ? "Default" : undefined}
    />
  );
}
