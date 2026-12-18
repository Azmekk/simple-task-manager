export type MemoryUsage = {
  usedBytes: number;
  totalBytes: number;
  installedBytes: number;
  committedBytes: number;
  commitLimitBytes: number;
  cachedBytes: number;
  pagedPoolBytes: number;
  nonPagedPoolBytes: number;
};

export type SystemUsage = {
  processorPercent: number;
  graphicsPercent: number;
  memory: MemoryUsage;
  diskBytesPerSecond: number;
  networkBitsPerSecond: number;
  uptimeSeconds: number;
};

type ResourceUsage = {
  processorPercent: number;
  memoryBytes: number;
  diskBytesPerSecond: number;
  networkBitsPerSecond: number;
};

export type ProcessUsage = ResourceUsage & {
  processId: number;
  startedAt: string;
  executableName: string;
  threadCount: number;
};

export type AppUsage = ResourceUsage & {
  id: string;
  name: string;
  executablePath: string | null;
  hasWindow: boolean;
  graphicsPercent: number;
  processes: ProcessUsage[];
};

export type SystemSample = {
  takenAtMilliseconds: number;
  system: SystemUsage;
  apps: AppUsage[];
  hasAppNetworkUsage: boolean;
};

export type ActiveRecording = {
  durationSeconds: number;
  appIds: string[];
};

export type LiveUpdate = {
  sample: SystemSample;
  activeRecording: ActiveRecording | null;
};
