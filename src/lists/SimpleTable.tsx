import type { ReactNode } from "react";
import { cn } from "@/components/ui/classNames";

type SimpleTableProps = { columns: string[]; children: ReactNode };

export function SimpleTable({ columns, children }: SimpleTableProps) {
  return (
    <div className="min-h-0 flex-1 overflow-auto">
      <table className="w-full border-separate border-spacing-0 text-left tabular-nums">
        <thead className="sticky top-0 z-10 bg-card">
          <tr>
            {columns.map((column) => (
              <th key={column} scope="col" className="px-2.5 py-2 font-medium text-muted">
                {column}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>{children}</tbody>
      </table>
    </div>
  );
}

type SimpleCellProps = { children: ReactNode; className?: string };

export function SimpleCell({ children, className }: SimpleCellProps) {
  return (
    <td
      className={cn(
        "max-w-0 truncate px-2.5 py-2.5 first:rounded-l-[10px] first:font-medium last:rounded-r-[10px] group-hover:bg-hover",
        className,
      )}
    >
      {children}
    </td>
  );
}

export function StatusDot({ isOn, label }: { isOn: boolean; label: string }) {
  return (
    <span className="inline-flex items-center gap-2">
      <span
        aria-hidden
        className={cn("size-2.5 rounded-[3px] border-2 border-hot", isOn && "bg-hot")}
      />
      {label}
    </span>
  );
}
