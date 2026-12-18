import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";
import type { AppUsage } from "./types";

const metricReportSchema = z.object({
  average: z.number(),
  peak: z.number(),
  points: z.array(z.number()),
});

const appReportSchema = z.object({
  appId: z.string(),
  name: z.string(),
  executablePath: z.string().nullable(),
  joinedAfterSeconds: z.number(),
  processorPercent: metricReportSchema,
  memoryBytes: metricReportSchema,
  // Null when it wasn't recorded.
  graphicsPercent: metricReportSchema.nullable(),
  ioBytesPerSecond: metricReportSchema.nullable(),
  networkBitsPerSecond: metricReportSchema.nullable(),
});

const recordingReportSchema = z.object({
  id: z.number(),
  durationSeconds: z.number(),
  totalMemoryBytes: z.number(),
  processorPercent: metricReportSchema,
  graphicsPercent: metricReportSchema,
  memoryBytes: metricReportSchema,
  diskBytesPerSecond: metricReportSchema,
  networkBitsPerSecond: metricReportSchema,
  apps: z.array(appReportSchema),
});

const recordingSummarySchema = z.object({
  id: z.number(),
  durationSeconds: z.number(),
  appNames: z.array(z.string()),
  peakProcessorPercent: z.number(),
  peakGraphicsPercent: z.number(),
  peakMemoryBytes: z.number(),
  totalMemoryBytes: z.number(),
});

export type MetricReport = z.infer<typeof metricReportSchema>;
export type AppReport = z.infer<typeof appReportSchema>;
export type RecordingReport = z.infer<typeof recordingReportSchema>;
export type RecordingSummary = z.infer<typeof recordingSummarySchema>;

export function startRecording() {
  return invoke<void>("start_recording");
}

export function monitorApp({ id, name, executablePath }: AppUsage) {
  return invoke<void>("monitor_app", { app: { id, name, executablePath } });
}

/** Returns the id of the saved recording. */
export function stopRecording() {
  return invoke<number | null>("stop_recording");
}

export async function loadActiveRecording() {
  return recordingReportSchema.nullable().parse(await invoke("load_active_recording"));
}

export async function listRecordings() {
  return z.array(recordingSummarySchema).parse(await invoke("list_recordings"));
}

export async function loadRecording(id: number) {
  return recordingReportSchema.parse(await invoke("load_recording", { id }));
}

export function deleteRecording(id: number) {
  return invoke<void>("delete_recording", { id });
}
