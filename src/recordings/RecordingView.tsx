import type { AppReport, MetricReport, RecordingReport } from "@/backend/recordings";
import { AppIcon } from "@/components/AppIcon";
import { InfoTip } from "@/components/InfoTip";
import { LineChart } from "@/components/LineChart";
import { DISK_EXPLANATION, IO_EXPLANATION } from "@/formatting/explanations";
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
      <h2 className="font-semibold">Whole PC</h2>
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
        <MetricCard
          label="Disk"
          report={recording.diskBytesPerSecond}
          format={formatDiskSpeed}
          explanation={DISK_EXPLANATION}
        />
        <MetricCard
          label="Network"
          report={recording.networkBitsPerSecond}
          format={formatNetworkSpeed}
        />
      </div>
      {recording.apps.length > 0 && <h2 className="mt-2 font-semibold">Monitored apps</h2>}
      {recording.apps.map((app) => (
        <AppReportCard key={app.appId} app={app} />
      ))}
    </div>
  );
}

function AppReportCard({ app }: { app: AppReport }) {
  return (
    <section className="group flex flex-col gap-4 rounded-[14px] bg-tile p-4">
      <div className="flex min-w-0 items-center gap-3">
        <AppIcon name={app.name} executablePath={app.executablePath} className="bg-card" />
        <div className="min-w-0">
          <h3 className="truncate font-semibold">{app.name}</h3>
          {app.joinedAfterSeconds > 0 && (
            <span className="text-muted">Added at {formatDuration(app.joinedAfterSeconds)}</span>
          )}
        </div>
      </div>
      <div className="grid grid-cols-3 gap-4">
        <AppMetric label="CPU" report={app.processorPercent} format={formatPercent} />
        <AppMetric label="GPU" report={app.graphicsPercent} format={formatPercent} />
        <AppMetric label="Memory" report={app.memoryBytes} format={formatBytes} />
      </div>
      <div className="grid grid-cols-2 gap-4">
        <AppMetric
          label="I/O"
          report={app.ioBytesPerSecond}
          format={formatDiskSpeed}
          explanation={IO_EXPLANATION}
        />
        <AppMetric label="Network" report={app.networkBitsPerSecond} format={formatNetworkSpeed} />
      </div>
    </section>
  );
}

type AppMetricProps = {
  label: string;
  report: MetricReport | null;
  format: (value: number) => string;
  explanation?: string;
};

function AppMetric({ label, report, format, explanation }: AppMetricProps) {
  const summary = report
    ? `${format(report.peak)} peak, ${format(report.average)} average`
    : "Not recorded";
  return (
    <div className="flex min-w-0 flex-col gap-1.5">
      <div className="flex items-center gap-1.5">
        <h4 className="text-muted">{label}</h4>
        {explanation && <InfoTip label={`About ${label}`} text={explanation} />}
      </div>
      <LineChart
        label={`${label}, ${summary}`}
        values={report?.points ?? []}
        maximum={report?.peak ?? 0}
        className="h-10"
      />
      <span className="truncate tabular-nums">{summary}</span>
    </div>
  );
}
