import { Field as ArkField } from "@ark-ui/react/field";
import type { ReactNode } from "react";

import { cn } from "../cn.ts";

/**
 * A labelled form control. Put an `Input`, `Textarea` or other Ark `Field.*` control inside;
 * Ark wires the label, helper text and error text to it.
 */
export function Field({
  label,
  hint,
  hideLabel,
  helperText,
  errorText,
  invalid,
  required,
  disabled,
  className,
  children,
}: {
  label: string;
  /** Muted text after the label. */
  hint?: string;
  /** Keep the label for assistive technology but not on screen. */
  hideLabel?: boolean;
  helperText?: ReactNode;
  /** Shown only while `invalid`. */
  errorText?: ReactNode;
  invalid?: boolean;
  required?: boolean;
  disabled?: boolean;
  className?: string;
  children: ReactNode;
}) {
  return (
    <ArkField.Root
      invalid={invalid}
      required={required}
      disabled={disabled}
      className={cn("flex min-w-0 flex-col gap-1 text-xs font-medium text-zinc-600", className)}
    >
      <ArkField.Label className={cn(hideLabel && "sr-only")}>
        {label} {hint && <span className="font-normal text-zinc-400">{hint}</span>}
      </ArkField.Label>
      {children}
      {helperText && (
        <ArkField.HelperText className="font-normal text-zinc-500">
          {helperText}
        </ArkField.HelperText>
      )}
      {errorText && (
        <ArkField.ErrorText className="font-normal text-rose-700">{errorText}</ArkField.ErrorText>
      )}
    </ArkField.Root>
  );
}
