import { create } from "zustand";
import { subscribeToLiveUpdates } from "@/backend/system";
import type { ActiveRecording, LiveUpdate, SystemSample, SystemUsage } from "@/backend/types";

export const HISTORY_SECONDS = 60;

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
    systemHistory: [...systemHistory, sample.system].slice(-HISTORY_SECONDS),
  }));
}

export function connectLiveStore() {
  return subscribeToLiveUpdates(applyUpdate);
}
