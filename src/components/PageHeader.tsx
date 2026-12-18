import type { ReactNode } from "react";

type PageHeaderProps = { title: string; children?: ReactNode };

export function PageHeader({ title, children }: PageHeaderProps) {
  return (
    <header className="flex min-h-11 flex-wrap items-center gap-3">
      <h1 className="mr-auto font-semibold text-2xl tracking-tight">{title}</h1>
      {children}
    </header>
  );
}
