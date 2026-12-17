import { Field } from "@ark-ui/react/field";
import type { ComponentProps } from "react";

import { cn } from "../cn.ts";
import { inputClass } from "./Input.tsx";

export function Textarea({
  className,
  tinted,
  ...props
}: ComponentProps<typeof Field.Textarea> & {
  /** Tints the field, to mark text that is not part of the main output. */
  tinted?: boolean;
}) {
  return (
    <Field.Textarea className={cn(inputClass, tinted && "bg-amber-50/50", className)} {...props} />
  );
}
