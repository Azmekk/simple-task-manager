import { create } from "zustand";
import { subscribeToLiveUpdates } from "@/backend/system";
import type { ActiveRecording, LiveUpdate, SystemSample, SystemUsage } from "@/backend/types";

export const HISTORY_SECONDS = 60;
/** One extra, so a gliding graph has a point to move out of view. */
const KEPT_SAMPLES = HISTORY_SECONDS + 1;

type LiveState = {
  sample: SystemSample | null;
  systemHistory: SystemUsage[];
  activeRecording: ActiveRecording | null;
};

export const useLiveStore = create<LiveState>(() => ({
  sample: null,
  systemHistory: [],
  activeRecording: null,
}));

function applyUpdate({ sample, activeRecording }: LiveUpdate) {
  useLiveStore.setState(({ systemHistory }) => ({
    sample,
    activeRecording,
    systemHistory: [...systemHistory, sample.system].slice(-KEPT_SAMPLES),
  }));
}

export function connectLiveStore() {
  return subscribeToLiveUpdates(applyUpdate);
}
