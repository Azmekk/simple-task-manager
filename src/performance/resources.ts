import type { SystemUsage } from "@/backend/types";
import {
  formatDiskSpeed,
  formatMemoryOfTotal,
  formatNetworkSpeed,
  formatNetworkSpeedInBytes,
  formatPercent,
} from "@/formatting/formatUsage";

export const RESOURCE_IDS = ["cpu", "memory", "disk", "network", "gpu"] as const;

export type ResourceId = (typeof RESOURCE_IDS)[number];

export type Resource = {
  label: string;
  read: (usage: SystemUsage) => number;
  format: (usage: SystemUsage) => string;
  formatScale: (maximum: number) => string;
  /** More detail for the large graph. */
  describe?: (usage: SystemUsage) => string;
  /** Left out for speeds, which have no fixed limit. */
  maximum?: (usage: SystemUsage) => number;
  smallestScale: number;
};

const MEGABYTE = 1024 ** 2;

export const RESOURCES: Record<ResourceId, Resource> = {
  cpu: {
    label: "CPU",
    read: (usage) => usage.processorPercent,
    format: (usage) => formatPercent(usage.processorPercent),
    formatScale: formatPercent,
    maximum: () => 100,
    smallestScale: 100,
  },
  memory: {
    label: "Memory",
    read: (usage) => usage.memory.usedBytes,
    format: ({ memory }) => formatMemoryOfTotal(memory.usedBytes, memory.totalBytes),
    formatScale: (bytes) => `${(bytes / 1024 ** 3).toFixed(1)} GB`,
    describe: ({ memory }) => formatPercent((memory.usedBytes / memory.totalBytes) * 100),
    maximum: ({ memory }) => memory.totalBytes,
    smallestScale: 1,
  },
  disk: {
    label: "Disk",
    read: (usage) => usage.diskBytesPerSecond,
    format: (usage) => formatDiskSpeed(usage.diskBytesPerSecond),
    formatScale: formatDiskSpeed,
    smallestScale: 10 * MEGABYTE,
  },
  network: {
    label: "Network",
    read: (usage) => usage.networkBitsPerSecond,
    format: (usage) => formatNetworkSpeed(usage.networkBitsPerSecond),
    formatScale: formatNetworkSpeed,
    describe: (usage) => formatNetworkSpeedInBytes(usage.networkBitsPerSecond),
    smallestScale: 1_000_000,
  },
  gpu: {
    label: "GPU",
    read: (usage) => usage.graphicsPercent,
    format: (usage) => formatPercent(usage.graphicsPercent),
    formatScale: formatPercent,
    maximum: () => 100,
    smallestScale: 100,
  },
};

/** The value at the top of a graph. */
export function findScaleMaximum(resource: Resource, history: SystemUsage[]) {
  const latest = history.at(-1);
  if (latest && resource.maximum) {
    return resource.maximum(latest);
  }
  return Math.max(resource.smallestScale, ...history.map(resource.read));
}
