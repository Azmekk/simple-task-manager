import { useHotkey } from "@tanstack/react-hotkeys";
import { type SortingState, useTable } from "@tanstack/react-table";
import { useVirtualizer } from "@tanstack/react-virtual";
import { ArrowDown, ArrowUp } from "lucide-react";
import { useRef, useState } from "react";
import { cn } from "@/components/ui/classNames";
import { useLiveStore } from "@/state/liveStore";
import { ProcessTableRow } from "./ProcessTableRow";
import { endRow } from "./processActions";
import {
  COLUMN_EXPLANATIONS,
  PROCESS_GRID_CLASS,
  processColumns,
  processTableFeatures,
} from "./processColumns";
import { matchesSearch, type ProcessRow } from "./processRow";
import { useSteadyRowOrder } from "./useSteadyRowOrder";

const ROW_HEIGHT = 46;
const DEFAULT_SORTING: SortingState = [{ id: "memoryBytes", desc: true }];

type ProcessTableProps = { rows: ProcessRow[]; searchText: string; hasAppNetworkUsage: boolean };

export function ProcessTable({ rows, searchText, hasAppNetworkUsage }: ProcessTableProps) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const [isPointerInside, setIsPointerInside] = useState(false);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const activeRecording = useLiveStore((state) => state.activeRecording);

  const table = useTable({
    features: processTableFeatures,
    columns: processColumns,
    data: rows,
    getRowId: (row) => row.id,
    getSubRows: (row) => row.children,
    initialState: { sorting: DEFAULT_SORTING },
    state: { globalFilter: searchText },
    globalFilterFn: (row, _columnId, filterValue) => matchesSearch(row.original, filterValue),
    getColumnCanGlobalFilter: (column) => column.id === "name",
    maxLeafRowFilterDepth: 0,
    enableSortingRemoval: false,
    // Every sample brings new data, which would otherwise collapse open apps.
    autoResetExpanded: false,
  });

  const { sorting, expanded } = table.state;
  const visibleRows = useSteadyRowOrder(
    table.getRowModel().rows,
    isPointerInside || selectedId !== null,
    JSON.stringify({ sorting, expanded, searchText }),
  );
  const virtualizer = useVirtualizer({
    count: visibleRows.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 6,
  });

  const selectedRow = visibleRows.find((row) => row.id === selectedId);
  useHotkey("Delete", () => selectedRow && endRow(selectedRow.original));
  useHotkey("Escape", () => setSelectedId(null));

  return (
    <div
      ref={scrollRef}
      onPointerEnter={() => setIsPointerInside(true)}
      onPointerLeave={() => setIsPointerInside(false)}
      className="min-h-0 flex-1 overflow-auto"
    >
      <table className="block min-w-[720px]">
        <thead className="sticky top-0 z-10 block bg-card">
          {table.getHeaderGroups().map((headerGroup) => (
            <tr key={headerGroup.id} className={PROCESS_GRID_CLASS}>
              {headerGroup.headers.map((header) => {
                const direction = header.column.getIsSorted();
                return (
                  <th key={header.id} scope="col" className="first:text-left not-first:text-right">
                    <button
                      type="button"
                      title={COLUMN_EXPLANATIONS[header.column.id]}
                      onClick={header.column.getToggleSortingHandler()}
                      className={cn(
                        "inline-flex items-center gap-1 rounded-lg px-2.5 py-2 font-medium text-muted hover:bg-hover",
                        direction && "text-foreground",
                      )}
                    >
                      <table.FlexRender header={header} />
                      {direction === "desc" && <ArrowDown className="size-3.5" />}
                      {direction === "asc" && <ArrowUp className="size-3.5" />}
                    </button>
                  </th>
                );
              })}
            </tr>
          ))}
        </thead>
        <tbody className="relative block" style={{ height: virtualizer.getTotalSize() }}>
          {virtualizer.getVirtualItems().map((item) => {
            const row = visibleRows[item.index];
            return (
              row && (
                <ProcessTableRow
                  key={row.id}
                  row={row.original}
                  isChild={row.depth > 0}
                  isExpanded={row.getIsExpanded()}
                  isSelected={row.id === selectedId}
                  isMonitored={activeRecording?.appIds.includes(row.original.app.id) ?? false}
                  hasAppNetworkUsage={hasAppNetworkUsage}
                  offset={item.start}
                  onSelect={() => setSelectedId(row.id === selectedId ? null : row.id)}
                  onToggleExpanded={() => row.toggleExpanded()}
                />
              )
            );
          })}
        </tbody>
      </table>
      {visibleRows.length === 0 && (
        <p className="p-3 text-muted">Nothing running matches that search. Try a shorter name.</p>
      )}
    </div>
  );
}
