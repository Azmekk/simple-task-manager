import { describe, expect, it } from "vitest";
import type { AppUsage, ProcessUsage } from "@/backend/types";
import { keepRowOrder } from "./keepRowOrder";
import { createAppRow, matchesSearch } from "./processRow";

const usage = {
  processorPercent: 1,
  memoryBytes: 1,
  diskBytesPerSecond: 0,
  networkBitsPerSecond: 0,
};

function createProcess(processId: number): ProcessUsage {
  return { ...usage, processId, startedAt: "1", executableName: "chrome.exe", threadCount: 1 };
}

function createApp(processes: ProcessUsage[]): AppUsage {
  return {
    ...usage,
    id: "chrome",
    name: "Google Chrome",
    executablePath: null,
    hasWindow: true,
    graphicsPercent: 0,
    processes,
  };
}

describe("process rows", () => {
  it("can expand only when an app has several processes", () => {
    expect(createAppRow(createApp([createProcess(1)])).children).toBeUndefined();
    expect(createAppRow(createApp([createProcess(1), createProcess(2)])).children).toHaveLength(2);
  });

  it("finds an app by name, executable or process id", () => {
    const row = createAppRow(createApp([createProcess(4120)]));
    expect(matchesSearch(row, "google")).toBe(true);
    expect(matchesSearch(row, "chrome.exe")).toBe(true);
    expect(matchesSearch(row, "4120")).toBe(true);
    expect(matchesSearch(row, "412")).toBe(false);
  });

  it("keeps the order while rows come and go", () => {
    const rows = [{ id: "new" }, { id: "first" }, { id: "second" }];
    const ordered = keepRowOrder(rows, ["second", "closed", "first"]);
    expect(ordered.map((row) => row.id)).toEqual(["second", "first", "new"]);
  });
});
