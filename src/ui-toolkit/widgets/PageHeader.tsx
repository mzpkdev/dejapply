import type { ReactNode } from "react";

export function PageHeader({
  title,
  description,
  children,
}: {
  title: string;
  description?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <header className="flex flex-col gap-1">
      <h1 className="font-serif text-3xl font-semibold tracking-tight">{title}</h1>
      {description && <p className="text-sm text-zinc-500">{description}</p>}
      {children}
    </header>
  );
}
