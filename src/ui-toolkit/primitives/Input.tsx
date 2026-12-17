import { Field } from "@ark-ui/react/field";
import type { ComponentProps } from "react";

import { cn } from "../cn.ts";

export const inputClass =
  "w-full rounded-md border border-zinc-300 bg-surface px-2.5 py-1.5 text-sm shadow-xs focus:border-accent focus:ring-2 focus:ring-accent/15 focus:outline-none data-invalid:border-rose-500";

/** A text input. Inside a `Field` it is wired to the label and messages by Ark. */
export function Input({ className, ...props }: ComponentProps<typeof Field.Input>) {
  return <Field.Input className={cn(inputClass, className)} {...props} />;
}
