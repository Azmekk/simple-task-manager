import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { Trash2 } from "lucide-react";
import { toast } from "sonner";
import { deleteRecording, type RecordingSummary } from "@/backend/recordings";
import { Button } from "@/components/ui/button";
import { formatDuration, formatRecordingDate } from "@/formatting/formatTime";
import { formatMemoryOfTotal, formatPercent } from "@/formatting/formatUsage";

export function RecordingList({ recordings }: { recordings: RecordingSummary[] }) {
  const queryClient = useQueryClient();
  const deletion = useMutation({
    mutationFn: deleteRecording,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["recordings"] }),
    onError: (error) => toast(String(error)),
  });

  return (
    <ul className="flex flex-col gap-1.5">
      {recordings.map((recording) => (
        <li key={recording.id} className="flex items-center gap-1 rounded-[14px] hover:bg-hover">
          <Link
            to="/history"
            search={{ recording: recording.id }}
            className="grid min-w-0 flex-1 grid-cols-[1.6fr_0.6fr_1.2fr_0.7fr_0.7fr_1.3fr] items-center gap-3 rounded-[14px] px-3 py-3 tabular-nums"
          >
            <strong className="truncate font-semibold">{formatRecordingDate(recording.id)}</strong>
            <span>{formatDuration(recording.durationSeconds)}</span>
            <span className="truncate text-muted">
              {recording.appNames.join(", ") || "Whole PC"}
            </span>
            <Peak label="CPU" value={formatPercent(recording.peakProcessorPercent)} />
            <Peak label="GPU" value={formatPercent(recording.peakGraphicsPercent)} />
            <Peak
              label="Memory"
              value={formatMemoryOfTotal(recording.peakMemoryBytes, recording.totalMemoryBytes)}
            />
          </Link>
          <Button
            variant="ghost"
            size="icon"
            aria-label={`Delete the recording from ${formatRecordingDate(recording.id)}`}
            onClick={() => deletion.mutate(recording.id)}
            className="mr-2"
          >
            <Trash2 />
          </Button>
        </li>
      ))}
    </ul>
  );
}

function Peak({ label, value }: { label: string; value: string }) {
  return (
    <span className="whitespace-nowrap">
      <span className="text-muted">{label}</span> {value}
    </span>
  );
}
