import { ChevronRight } from "lucide-react";
import type { CSSProperties, ReactNode } from "react";
import { AppIcon } from "@/components/AppIcon";
import { NetworkSpeed } from "@/components/NetworkSpeed";
import { Button } from "@/components/ui/button";
import { cn } from "@/components/ui/classNames";
import { formatBytes, formatDiskSpeed, formatPercent } from "@/formatting/formatUsage";
import { endRow, startMonitoring } from "./processActions";
import { PROCESS_GRID_CLASS } from "./processColumns";
import type { ProcessRow } from "./processRow";

const MEGABYTE = 1024 ** 2;

/** The values at which a cell reaches its strongest colour. */
const STRONG_USAGE = {
  processorPercent: 25,
  memoryBytes: 3072 * MEGABYTE,
  diskBytesPerSecond: 50 * MEGABYTE,
  networkBitsPerSecond: 50_000_000,
};

type ProcessTableRowProps = {
  row: ProcessRow;
  isChild: boolean;
  isExpanded: boolean;
  isSelected: boolean;
  isMonitored: boolean;
  hasAppNetworkUsage: boolean;
  offset: number;
  onSelect: () => void;
  onToggleExpanded: () => void;
};

export function ProcessTableRow({
  row,
  isChild,
  isExpanded,
  isSelected,
  isMonitored,
  hasAppNetworkUsage,
  offset,
  onSelect,
  onToggleExpanded,
}: ProcessTableRowProps) {
  return (
    <tr
      aria-selected={isSelected}
      style={{ transform: `translateY(${offset}px)` }}
      className={cn(
        PROCESS_GRID_CLASS,
        "group absolute inset-x-0 h-11 rounded-[10px] tabular-nums hover:bg-hover",
        isSelected && "bg-selected hover:bg-selected",
      )}
    >
      <th
        scope="row"
        className={cn("flex min-w-0 items-center gap-1.5 pl-2 font-medium", isChild && "pl-12")}
      >
        <button
          type="button"
          aria-label={isExpanded ? `Collapse ${row.name}` : `Expand ${row.name}`}
          aria-expanded={isExpanded}
          onClick={onToggleExpanded}
          className={cn(
            "grid size-7 shrink-0 place-items-center rounded-lg hover:bg-line",
            !row.children && "invisible",
          )}
        >
          <ChevronRight
            className={cn("size-4 transition-transform duration-200", isExpanded && "rotate-90")}
          />
        </button>
        <button
          type="button"
          onClick={onSelect}
          className="flex h-11 min-w-0 flex-1 items-center gap-3 text-left"
        >
          {!isChild && <AppIcon name={row.name} executablePath={row.app.executablePath} />}
          <span className="truncate">{row.name}</span>
          {row.children && <span className="text-muted">({row.children.length})</span>}
        </button>
      </th>
      <UsageCell value={row.processorPercent} strongValue={STRONG_USAGE.processorPercent}>
        {formatPercent(row.processorPercent)}
      </UsageCell>
      <UsageCell value={row.memoryBytes} strongValue={STRONG_USAGE.memoryBytes}>
        {formatBytes(row.memoryBytes)}
      </UsageCell>
      <UsageCell value={row.diskBytesPerSecond} strongValue={STRONG_USAGE.diskBytesPerSecond}>
        {formatDiskSpeed(row.diskBytesPerSecond)}
      </UsageCell>
      <UsageCell value={row.networkBitsPerSecond} strongValue={STRONG_USAGE.networkBitsPerSecond}>
        {hasAppNetworkUsage ? <NetworkSpeed bitsPerSecond={row.networkBitsPerSecond} /> : "–"}
      </UsageCell>
      <td
        className={cn(
          "flex justify-end gap-1.5 pr-2 opacity-0 transition-opacity duration-100 focus-within:opacity-100 group-hover:opacity-100",
          isSelected && "opacity-100",
        )}
      >
        {!isChild && (
          <Button
            variant="quiet"
            size="small"
            disabled={isMonitored}
            onClick={() => startMonitoring(row.app)}
          >
            {isMonitored ? "Monitoring" : "Monitor"}
          </Button>
        )}
        <Button variant="danger" size="small" onClick={() => endRow(row)}>
          End
        </Button>
      </td>
    </tr>
  );
}

type UsageCellProps = { value: number; strongValue: number; children: ReactNode };

function UsageCell({ value, strongValue, children }: UsageCellProps) {
  const heat = Math.min(value / strongValue, 1);
  return (
    <td
      style={{ "--heat": heat.toFixed(2) } as CSSProperties}
      className="heat-cell group/network mx-0.5 rounded-lg px-2.5 py-2 text-right"
    >
      {children}
    </td>
  );
}
