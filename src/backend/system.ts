import { Channel, invoke } from "@tauri-apps/api/core";
import { z } from "zod";
import type { LiveUpdate, ProcessUsage } from "./types";

const serviceSchema = z.object({
  name: z.string(),
  displayName: z.string(),
  processId: z.number().nullable(),
  isRunning: z.boolean(),
});

const startupAppSchema = z.object({
  name: z.string(),
  command: z.string(),
  isEnabled: z.boolean(),
  runsForAllUsers: z.boolean(),
});

export type ServiceEntry = z.infer<typeof serviceSchema>;
export type StartupApp = z.infer<typeof startupAppSchema>;

export function subscribeToLiveUpdates(onUpdate: (update: LiveUpdate) => void) {
  const channel = new Channel<LiveUpdate>(onUpdate);
  return invoke<void>("subscribe_to_live_updates", { channel });
}

export function endProcesses(processes: ProcessUsage[]) {
  const references = processes.map(({ processId, startedAt }) => ({ processId, startedAt }));
  return invoke<void>("end_processes", { processes: references });
}

/** Returns an address that works in an image tag. */
export async function loadAppIcon(executablePath: string) {
  const png = await invoke<ArrayBuffer>("load_app_icon", { executablePath });
  return URL.createObjectURL(new Blob([png], { type: "image/png" }));
}

export async function listServices() {
  return z.array(serviceSchema).parse(await invoke("list_services"));
}

export async function listStartupApps() {
  return z.array(startupAppSchema).parse(await invoke("list_startup_apps"));
}

export function openWindowsTaskManager() {
  return invoke<void>("open_windows_task_manager");
}

export function restartAsAdministrator() {
  return invoke<void>("restart_as_administrator");
}

export function quit() {
  return invoke<void>("quit");
}
