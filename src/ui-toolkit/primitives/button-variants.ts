import { cn } from "../cn.ts";

const base = "disabled:pointer-events-none disabled:opacity-40";

export const buttonVariants = {
  primary: "bg-action text-white hover:bg-[#165447]",
  secondary: "border border-zinc-300 bg-surface text-zinc-800 hover:bg-zinc-50",
  danger: "bg-rose-600 text-white hover:bg-rose-800",
  /** Quiet text button, for row actions and "+ Add" links. */
  ghost: "text-zinc-500 hover:text-zinc-900 disabled:opacity-30",
  link: "text-sky-700 hover:underline",
} as const;

export const buttonSizes = {
  md: "rounded-md px-3 py-1.5 text-sm font-medium",
  sm: "rounded-md px-2 py-1 text-xs font-medium",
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
