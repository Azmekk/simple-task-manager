import { useQuery } from "@tanstack/react-query";
import { getRouteApi, Link } from "@tanstack/react-router";
import { ArrowLeft, Circle } from "lucide-react";
import { listRecordings, loadActiveRecording, loadRecording } from "@/backend/recordings";
import { PageHeader } from "@/components/PageHeader";
import { Button } from "@/components/ui/button";
import { formatDuration, formatRecordingDate } from "@/formatting/formatTime";
import { useLiveStore } from "@/state/liveStore";
import { RecordingList } from "./RecordingList";
import { RecordingView } from "./RecordingView";
import { beginRecording } from "./recordingActions";

const route = getRouteApi("/history");

export function RecordingsScreen() {
  const { recording: selectedId } = route.useSearch();
  const isRecording = useLiveStore((state) => state.activeRecording !== null);

  if (selectedId !== undefined) {
    return <SavedRecording recordingId={selectedId} />;
  }
  return isRecording ? <RunningRecording /> : <RecordingOverview />;
}

function RecordingOverview() {
  const { data: recordings = [], isSuccess } = useQuery({
    queryKey: ["recordings"],
    queryFn: listRecordings,
  });

  return (
    <>
      <PageHeader title="App history">
        <Button onClick={beginRecording}>
          <Circle className="fill-current" />
          Record usage
        </Button>
      </PageHeader>
      <p className="max-w-[70ch] text-muted">
        Record while you game or edit to see how your CPU, GPU and memory peak. To follow a specific
        app too, press Monitor next to it in Processes.
      </p>
      <div className="min-h-0 flex-1 overflow-auto">
        <RecordingList recordings={recordings} />
        {isSuccess && recordings.length === 0 && (
          <p className="text-muted">Your recordings will show up here.</p>
        )}
      </div>
    </>
  );
}

function RunningRecording() {
  const { data: recording } = useQuery({
    queryKey: ["active-recording"],
    queryFn: loadActiveRecording,
    refetchInterval: 1_000,
    gcTime: 0,
  });

  return (
    <>
      <PageHeader title="App history">
        {recording && (
          <span className="text-muted tabular-nums">
            Recording {formatDuration(recording.durationSeconds)}
          </span>
        )}
      </PageHeader>
      <div className="min-h-0 flex-1 overflow-auto">
        {recording && <RecordingView recording={recording} />}
      </div>
    </>
  );
}

function SavedRecording({ recordingId }: { recordingId: number }) {
  const { data: recording, error } = useQuery({
    queryKey: ["recording", recordingId],
    queryFn: () => loadRecording(recordingId),
    retry: false,
  });

  return (
    <>
      <PageHeader title={formatRecordingDate(recordingId)}>
        {recording && (
          <span className="text-muted tabular-nums">
            {formatDuration(recording.durationSeconds)} long
          </span>
        )}
        <Button asChild variant="quiet">
          <Link to="/history">
            <ArrowLeft />
            All recordings
          </Link>
        </Button>
      </PageHeader>
      <div className="min-h-0 flex-1 overflow-auto">
        {error && <p className="text-muted">{String(error)}</p>}
        {recording && <RecordingView recording={recording} />}
      </div>
    </>
  );
}
