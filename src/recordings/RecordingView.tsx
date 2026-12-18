import type { AppReport, RecordingReport } from "@/backend/recordings";
import { AppIcon } from "@/components/AppIcon";
import { LineChart } from "@/components/LineChart";
import { formatDuration } from "@/formatting/formatTime";
import {
  formatBytes,
  formatDiskSpeed,
  formatMemoryOfTotal,
  formatNetworkSpeed,
  formatPercent,
} from "@/formatting/formatUsage";
import { MetricCard } from "./MetricCard";

export function RecordingView({ recording }: { recording: RecordingReport }) {
  const { totalMemoryBytes } = recording;
  return (
    <div className="flex flex-col gap-3">
      <div className="grid grid-cols-3 gap-2.5">
        <MetricCard
          label="CPU"
          report={recording.processorPercent}
          format={formatPercent}
          maximum={100}
        />
        <MetricCard
          label="GPU"
          report={recording.graphicsPercent}
          format={formatPercent}
          maximum={100}
        />
        <MetricCard
          label="Memory"
          report={recording.memoryBytes}
          format={(bytes) => formatMemoryOfTotal(bytes, totalMemoryBytes)}
          maximum={totalMemoryBytes}
        />
      </div>
      <div className="grid grid-cols-2 gap-2.5">
        <MetricCard label="Disk" report={recording.diskBytesPerSecond} format={formatDiskSpeed} />
        <MetricCard
          label="Network"
          report={recording.networkBitsPerSecond}
          format={formatNetworkSpeed}
        />
      </div>
      {recording.apps.map((app) => (
        <AppReportCard key={app.appId} app={app} />
      ))}
    </div>
  );
}

function AppReportCard({ app }: { app: AppReport }) {
  const { processorPercent, memoryBytes } = app;
  return (
    <section className="group grid grid-cols-[minmax(160px,1fr)_1fr_1fr] items-center gap-4 rounded-[14px] bg-tile p-4">
      <div className="flex min-w-0 items-center gap-3">
        <AppIcon name={app.name} executablePath={app.executablePath} className="bg-card" />
        <div className="min-w-0">
          <h3 className="truncate font-semibold">{app.name}</h3>
          {app.joinedAfterSeconds > 0 && (
            <span className="text-muted">Added at {formatDuration(app.joinedAfterSeconds)}</span>
          )}
        </div>
      </div>
      <AppMetric
        label="CPU"
        values={processorPercent.points}
        peak={processorPercent.peak}
        summary={`${formatPercent(processorPercent.peak)} peak, ${formatPercent(processorPercent.average)} average`}
      />
      <AppMetric
        label="Memory"
        values={memoryBytes.points}
        peak={memoryBytes.peak}
        summary={`${formatBytes(memoryBytes.peak)} peak, ${formatBytes(memoryBytes.average)} average`}
      />
    </section>
  );
}

type AppMetricProps = { label: string; values: number[]; peak: number; summary: string };

function AppMetric({ label, values, peak, summary }: AppMetricProps) {
  return (
    <div className="flex min-w-0 flex-col gap-1.5">
      <LineChart label={`${label}, ${summary}`} values={values} maximum={peak} className="h-10" />
      <span className="truncate tabular-nums">
        <span className="text-muted">{label}</span> {summary}
      </span>
    </div>
  );
}
