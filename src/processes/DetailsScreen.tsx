import { useDebouncedValue } from "@tanstack/react-pacer";
import {
  createColumnHelper,
  createSortedRowModel,
  rowSortingFeature,
  type SortingState,
  sortFn_text,
  tableFeatures,
  useTable,
} from "@tanstack/react-table";
import { useVirtualizer } from "@tanstack/react-virtual";
import { ArrowDown, ArrowUp } from "lucide-react";
import { useMemo, useRef, useState } from "react";
import type { AppUsage, ProcessUsage } from "@/backend/types";
import { PageHeader } from "@/components/PageHeader";
import { SearchField } from "@/components/SearchField";
import { Button } from "@/components/ui/button";
import { formatBytes, formatPercent } from "@/formatting/formatUsage";
import { useLiveStore } from "@/state/liveStore";
import { endRow } from "./processActions";
import { createProcessRow } from "./processRow";
import { useSteadyRowOrder } from "./useSteadyRowOrder";

type ProcessDetails = ProcessUsage & { id: string; app: AppUsage };

const ROW_HEIGHT = 40;
const DETAILS_GRID_CLASS =
  "grid grid-cols-[minmax(160px,1fr)_minmax(140px,1fr)_88px_88px_88px_100px_80px] items-center";
const DEFAULT_SORTING: SortingState = [{ id: "executableName", desc: false }];

const features = tableFeatures({
  rowSortingFeature,
  sortedRowModel: createSortedRowModel(),
  sortFns: { text: sortFn_text },
});
const columnHelper = createColumnHelper<typeof features, ProcessDetails>();
const columns = columnHelper.columns([
  columnHelper.accessor("executableName", { header: "Process", sortFn: "text" }),
  columnHelper.accessor((process) => process.app.name, {
    id: "appName",
    header: "App",
    sortFn: "text",
  }),
  columnHelper.accessor("processId", { header: "PID" }),
  columnHelper.accessor("threadCount", { header: "Threads", sortDescFirst: true }),
  columnHelper.accessor("processorPercent", {
    header: "CPU",
    sortDescFirst: true,
    cell: (cell) => formatPercent(cell.getValue()),
  }),
  columnHelper.accessor("memoryBytes", {
    header: "Memory",
    sortDescFirst: true,
    cell: (cell) => formatBytes(cell.getValue()),
  }),
]);

function listProcesses(apps: AppUsage[], searchText: string): ProcessDetails[] {
  const search = searchText.trim().toLowerCase();
  return apps
    .flatMap((app) =>
      app.processes.map((process) => ({
        ...process,
        app,
        id: `${process.processId}-${process.startedAt}`,
      })),
    )
    .filter(
      (process) =>
        String(process.processId).startsWith(search) ||
        process.executableName.toLowerCase().includes(search) ||
        process.app.name.toLowerCase().includes(search),
    );
}

export function DetailsScreen() {
  const apps = useLiveStore((state) => state.sample?.apps);
  const scrollRef = useRef<HTMLDivElement>(null);
  const [isPointerInside, setIsPointerInside] = useState(false);
  const [searchText, setSearchText] = useState("");
  const [appliedSearch] = useDebouncedValue(searchText, { wait: 80 });
  const processes = useMemo(() => listProcesses(apps ?? [], appliedSearch), [apps, appliedSearch]);

  const table = useTable({
    features,
    columns,
    data: processes,
    getRowId: (process) => process.id,
    initialState: { sorting: DEFAULT_SORTING },
    enableSortingRemoval: false,
  });
  const rows = useSteadyRowOrder(
    table.getRowModel().rows,
    isPointerInside,
    JSON.stringify({ sorting: table.state.sorting, appliedSearch }),
  );
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 6,
  });

  return (
    <>
      <PageHeader title="Details">
        <span className="text-muted">{processes.length} processes</span>
        <SearchField placeholder="Name or PID" value={searchText} onChange={setSearchText} />
      </PageHeader>
      <div
        ref={scrollRef}
        onPointerEnter={() => setIsPointerInside(true)}
        onPointerLeave={() => setIsPointerInside(false)}
        className="min-h-0 flex-1 overflow-auto"
      >
        <table className="block min-w-[700px] text-left tabular-nums">
          <thead className="sticky top-0 z-10 block bg-card">
            {table.getHeaderGroups().map((headerGroup) => (
              <tr key={headerGroup.id} className={DETAILS_GRID_CLASS}>
                {headerGroup.headers.map((header) => (
                  <th key={header.id} scope="col">
                    <button
                      type="button"
                      onClick={header.column.getToggleSortingHandler()}
                      className="inline-flex items-center gap-1 rounded-lg px-2.5 py-2 font-medium text-muted hover:bg-hover"
                    >
                      <table.FlexRender header={header} />
                      {header.column.getIsSorted() === "desc" && <ArrowDown className="size-3.5" />}
                      {header.column.getIsSorted() === "asc" && <ArrowUp className="size-3.5" />}
                    </button>
                  </th>
                ))}
              </tr>
            ))}
          </thead>
          <tbody className="relative block" style={{ height: virtualizer.getTotalSize() }}>
            {virtualizer.getVirtualItems().map((item) => {
              const row = rows[item.index];
              return (
                row && (
                  <tr
                    key={row.id}
                    style={{ transform: `translateY(${item.start}px)` }}
                    className={`${DETAILS_GRID_CLASS} group absolute inset-x-0 h-10 rounded-[10px] hover:bg-hover`}
                  >
                    {row.getAllCells().map((cell) => (
                      <td key={cell.id} className="truncate px-2.5 first:font-medium">
                        <table.FlexRender cell={cell} />
                      </td>
                    ))}
                    <td className="pr-2 text-right opacity-0 focus-within:opacity-100 group-hover:opacity-100">
                      <Button
                        variant="danger"
                        size="small"
                        onClick={() => endRow(createProcessRow(row.original.app, row.original))}
                      >
                        End
                      </Button>
                    </td>
                  </tr>
                )
              );
            })}
          </tbody>
        </table>
      </div>
    </>
  );
}
