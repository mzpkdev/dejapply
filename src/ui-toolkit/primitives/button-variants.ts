import { cn } from "../cn.ts";

const base = "disabled:pointer-events-none disabled:opacity-40";

export const buttonVariants = {
  primary: "font-semibold text-accent hover:bg-zinc-100",
  secondary: "text-zinc-800 hover:bg-zinc-100 hover:text-accent",
  danger: "text-rose-700 hover:bg-rose-50",
  /** Quiet text button, for row actions and "+ Add" links. */
  ghost: "text-zinc-500 hover:text-accent hover:underline underline-offset-4 disabled:opacity-30",
  link: "text-accent hover:underline underline-offset-4",
} as const;

export const buttonSizes = {
  md: "px-3 py-1.5 text-sm",
  sm: "px-2 py-1 text-xs",
  /** Inline text, no padding. */
  xs: "text-xs",
} as const;

export type ButtonVariant = keyof typeof buttonVariants;
export type ButtonSize = keyof typeof buttonSizes;

/** Class names for a button; `className` wins over the variant on conflicts. */
export function buttonClass(
  variant: ButtonVariant = "secondary",
  size: ButtonSize = "md",
  className?: string,
): string {
  return cn(base, buttonVariants[variant], buttonSizes[size], className);
}
