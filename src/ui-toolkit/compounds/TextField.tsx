import { Field } from "../primitives/Field.tsx";
import { Input } from "../primitives/Input.tsx";
import { Textarea } from "../primitives/Textarea.tsx";

type FieldProps = {
  label: string;
  hint?: string;
  hideLabel?: boolean;
  helperText?: string;
  errorText?: string;
  className?: string;
  placeholder?: string;
  required?: boolean;
};

/** A labelled single-line input. */
export function TextField({
  value,
  onChange,
  type = "text",
  placeholder,
  required,
  ...field
}: FieldProps & {
  value: string;
  onChange: (value: string) => void;
  type?: "text" | "number" | "date";
}) {
  return (
    <Field {...field} required={required} invalid={Boolean(field.errorText)}>
      <Input
        type={type}
        value={value}
        placeholder={placeholder}
        onChange={(event) => onChange(event.target.value)}
      />
    </Field>
  );
}

/** A labelled multi-line input. */
export function TextAreaField({
  value,
  onChange,
  rows = 2,
  placeholder,
  tinted,
  required,
  ...field
}: FieldProps & {
  value: string;
  onChange: (value: string) => void;
  rows?: number;
  tinted?: boolean;
}) {
  return (
    <Field {...field} required={required} invalid={Boolean(field.errorText)}>
      <Textarea
        value={value}
        rows={rows}
        tinted={tinted}
        placeholder={placeholder}
        onChange={(event) => onChange(event.target.value)}
      />
    </Field>
  );
}
