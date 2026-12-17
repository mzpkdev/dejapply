import { ark } from "@ark-ui/react/factory";
import type { ComponentProps } from "react";

import { buttonClass, type ButtonSize, type ButtonVariant } from "./button-variants.ts";

export type ButtonProps = ComponentProps<typeof ark.button> & {
  variant?: ButtonVariant;
  size?: ButtonSize;
};

export function Button({ variant, size, className, type = "button", ...props }: ButtonProps) {
  return <ark.button type={type} className={buttonClass(variant, size, className)} {...props} />;
}
