import type { ReactNode } from "react";

export const PRIVATE_HINT = "Private notes — used for tailoring, never printed";
export type EditorProps<T> = { value: T; onChange: (value: T) => void };

export const DATE_HINT = "YYYY or YYYY-MM";

export function Meta({ children }: { children: ReactNode }) {
  return <span className="text-zinc-500">{children}</span>;
}

export function Tags({ items }: { items: string[] }) {
  if (items.length === 0) return null;
  return <p className="text-xs text-zinc-500">{items.join(" · ")}</p>;
}

export function Highlights({ items }: { items: { bullet: string }[] }) {
  if (items.length === 0) return null;
  return (
    <ul className="mt-1 list-disc pl-5 text-xs text-zinc-700">
      {items.map((h, i) => (
        <li key={i}>{h.bullet}</li>
      ))}
    </ul>
  );
}
