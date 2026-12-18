import type { MetricReport } from "@/backend/recordings";
import { InfoTip } from "@/components/InfoTip";
import { LineChart } from "@/components/LineChart";

type MetricCardProps = {
  label: string;
  report: MetricReport;
  format: (value: number) => string;
  /** The graph scales to the peak when there is no fixed limit. */
  maximum?: number;
  explanation?: string;
};

export function MetricCard({
  label,
  report,
  format,
  maximum = report.peak,
  explanation,
}: MetricCardProps) {
  return (
    <div className="flex min-w-0 flex-col gap-2 rounded-[14px] bg-tile p-4">
      <div className="flex items-center gap-1.5">
        <h3 className="text-muted">{label}</h3>
        {explanation && <InfoTip label={`About ${label}`} text={explanation} />}
      </div>
      <div>
        <strong className="font-semibold text-xl tabular-nums">{format(report.peak)}</strong>
        <span className="text-muted"> peak</span>
      </div>
      <LineChart
        label={`${label} during the recording, peak ${format(report.peak)}`}
        values={report.points}
        maximum={maximum}
        className="h-16"
      />
      <span className="text-muted tabular-nums">{format(report.average)} average</span>
    </div>
  );
}
