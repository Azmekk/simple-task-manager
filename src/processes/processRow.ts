import type { AppUsage, ProcessUsage } from "@/backend/types";

/** An app, or one of its processes when the app is expanded. */
export type ProcessRow = {
  id: string;
  name: string;
  app: AppUsage;
  processes: ProcessUsage[];
  processorPercent: number;
  memoryBytes: number;
  diskBytesPerSecond: number;
  networkBitsPerSecond: number;
  children?: ProcessRow[];
};

export function createAppRow(app: AppUsage): ProcessRow {
  return {
    ...app,
    app,
    children:
      app.processes.length > 1
        ? app.processes.map((process) => createProcessRow(app, process))
        : undefined,
  };
}

export function createProcessRow(app: AppUsage, process: ProcessUsage): ProcessRow {
  return {
    ...process,
    id: `${process.processId}-${process.startedAt}`,
    name: `${process.executableName} (${process.processId})`,
    app,
    processes: [process],
  };
}

/** Matches part of the name, or a full process id. */
export function matchesSearch(row: ProcessRow, searchText: string) {
  const search = searchText.trim().toLowerCase();
  return (
    row.name.toLowerCase().includes(search) ||
    row.processes.some(
      (process) =>
        String(process.processId) === search ||
        process.executableName.toLowerCase().includes(search),
    )
  );
}
