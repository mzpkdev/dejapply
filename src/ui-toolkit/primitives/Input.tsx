import { Field } from "@ark-ui/react/field";
import type { ComponentProps } from "react";

import { cn } from "../cn.ts";

export const inputClass = "field-line w-full py-1.5 text-sm";

/** A text input. Inside a `Field` it is wired to the label and messages by Ark. */
export function Input({ className, ...props }: ComponentProps<typeof Field.Input>) {
  return <Field.Input className={cn(inputClass, className)} {...props} />;
}
