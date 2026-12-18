import type { MemoryUsage } from "@/backend/types";
import { formatBytes, formatMemoryOfTotal } from "@/formatting/formatUsage";

export function MemoryDetails({ memory }: { memory: MemoryUsage }) {
  const details = [
    { label: "In use", value: formatMemoryOfTotal(memory.usedBytes, memory.totalBytes) },
    { label: "Available", value: formatBytes(memory.totalBytes - memory.usedBytes) },
    {
      label: "Committed",
      value: formatMemoryOfTotal(memory.committedBytes, memory.commitLimitBytes),
    },
    { label: "Cached", value: formatBytes(memory.cachedBytes) },
    { label: "Installed", value: formatBytes(memory.installedBytes) },
    {
      label: "Reserved for hardware",
      value: formatBytes(memory.installedBytes - memory.totalBytes),
    },
    { label: "Paged pool", value: formatBytes(memory.pagedPoolBytes) },
    { label: "Non-paged pool", value: formatBytes(memory.nonPagedPoolBytes) },
  ];

  return (
    <dl className="grid grid-cols-4 gap-x-4 gap-y-3">
      {details.map(({ label, value }) => (
        <div key={label}>
          <dt className="text-muted">{label}</dt>
          <dd className="font-semibold text-base tabular-nums">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
