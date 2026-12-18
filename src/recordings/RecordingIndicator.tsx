import { useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate } from "@tanstack/react-router";
import { AnimatePresence, motion } from "motion/react";
import { Button } from "@/components/ui/button";
import { formatDuration } from "@/formatting/formatTime";
import { useLiveStore } from "@/state/liveStore";
import { finishRecording } from "./recordingActions";

/** Stays in the sidebar on every screen while a recording runs. */
export function RecordingIndicator() {
  const activeRecording = useLiveStore((state) => state.activeRecording);
  const queryClient = useQueryClient();
  const navigate = useNavigate();

  const stop = async () => {
    const recordingId = await finishRecording();
    await queryClient.invalidateQueries({ queryKey: ["recordings"] });
    if (recordingId !== null) {
      await navigate({ to: "/history", search: { recording: recordingId } });
    }
  };

  return (
    <AnimatePresence>
      {activeRecording && (
        <motion.div
          initial={{ opacity: 0, y: 24, scale: 0.96 }}
          animate={{ opacity: 1, y: 0, scale: 1 }}
          exit={{ opacity: 0, scale: 0.96 }}
          transition={{ type: "spring", stiffness: 500, damping: 30 }}
          className="mb-1 flex flex-col gap-2.5 rounded-[14px] bg-card p-3"
        >
          <Link to="/history" className="flex items-center gap-2 font-semibold tabular-nums">
            <span aria-hidden className="size-2.5 animate-pulse rounded-full bg-hot" />
            Recording {formatDuration(activeRecording.durationSeconds)}
          </Link>
          <Button variant="danger" size="small" onClick={stop}>
            Stop
          </Button>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
