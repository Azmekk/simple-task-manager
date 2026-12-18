import {
  columnFilteringFeature,
  createColumnHelper,
  createExpandedRowModel,
  createFilteredRowModel,
  createSortedRowModel,
  globalFilteringFeature,
  rowExpandingFeature,
  rowSortingFeature,
  sortFn_text,
  tableFeatures,
} from "@tanstack/react-table";
import { IO_EXPLANATION } from "@/formatting/explanations";
import type { ProcessRow } from "./processRow";

export const processTableFeatures = tableFeatures({
  columnFilteringFeature,
  globalFilteringFeature,
  rowExpandingFeature,
  rowSortingFeature,
  filteredRowModel: createFilteredRowModel(),
  sortedRowModel: createSortedRowModel(),
  expandedRowModel: createExpandedRowModel(),
  sortFns: { text: sortFn_text },
});

const columnHelper = createColumnHelper<typeof processTableFeatures, ProcessRow>();

export const processColumns = columnHelper.columns([
  columnHelper.accessor("name", { header: "Name", sortFn: "text", sortDescFirst: false }),
  columnHelper.accessor("processorPercent", { header: "CPU", sortDescFirst: true }),
  columnHelper.accessor("memoryBytes", { header: "Memory", sortDescFirst: true }),
  columnHelper.accessor("diskBytesPerSecond", { header: "I/O", sortDescFirst: true }),
  columnHelper.accessor("networkBitsPerSecond", { header: "Network", sortDescFirst: true }),
]);

/** Shown when hovering a column header. */
export const COLUMN_EXPLANATIONS: Record<string, string> = {
  diskBytesPerSecond: IO_EXPLANATION,
};

export const PROCESS_GRID_CLASS =
  "grid grid-cols-[minmax(180px,1fr)_84px_96px_96px_104px_164px] items-center";
