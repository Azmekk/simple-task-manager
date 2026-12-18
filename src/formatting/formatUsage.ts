const KILOBYTE = 1024;
const MEGABYTE = KILOBYTE * 1024;
const GIGABYTE = MEGABYTE * 1024;
const MEGABIT = 1_000_000;
const BITS_PER_BYTE = 8;

export function formatPercent(percent: number) {
  if (percent < 0.05) {
    return "0%";
  }
  return `${percent.toFixed(percent < 10 ? 1 : 0)}%`;
}

export function formatBytes(bytes: number) {
  if (bytes >= GIGABYTE) {
    return `${(bytes / GIGABYTE).toFixed(1)} GB`;
  }
  if (bytes >= MEGABYTE) {
    return `${Math.round(bytes / MEGABYTE)} MB`;
  }
  return `${Math.round(bytes / KILOBYTE)} KB`;
}

/** For example "21.5 / 27.8 GB". */
export function formatMemoryOfTotal(usedBytes: number, totalBytes: number) {
  return `${(usedBytes / GIGABYTE).toFixed(1)} / ${(totalBytes / GIGABYTE).toFixed(1)} GB`;
}

export function formatDiskSpeed(bytesPerSecond: number) {
  const megabytes = bytesPerSecond / MEGABYTE;
  return megabytes < 0.05 ? "0 MB/s" : `${megabytes.toFixed(1)} MB/s`;
}

export function formatNetworkSpeed(bitsPerSecond: number) {
  return bitsPerSecond < MEGABIT
    ? `${Math.round(bitsPerSecond / 1000)} Kbps`
    : `${(bitsPerSecond / MEGABIT).toFixed(1)} Mbps`;
}

/** The same speed in the units used for downloads, for example "500 KB/s, 0.50 MB/s". */
export function formatNetworkSpeedInBytes(bitsPerSecond: number) {
  const kilobytes = bitsPerSecond / BITS_PER_BYTE / 1000;
  return `${Math.round(kilobytes).toLocaleString("en-US")} KB/s, ${(kilobytes / 1000).toFixed(2)} MB/s`;
}
