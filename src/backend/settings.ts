import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";

const settingsSchema = z.object({
  theme: z.enum(["system", "light", "dark"]),
  isShortcutEnabled: z.boolean(),
  checksForUpdates: z.boolean(),
});

const startupDataSchema = z.object({
  settings: settingsSchema,
  isAdministrator: z.boolean(),
  startsWithWindows: z.boolean(),
  alwaysAdministrator: z.boolean(),
  canAlwaysBeAdministrator: z.boolean(),
});

export type Settings = z.infer<typeof settingsSchema>;
export type Theme = Settings["theme"];
export type StartupData = z.infer<typeof startupDataSchema>;

declare global {
  interface Window {
    startupData?: unknown;
  }
}

/** Placed on the window by Rust before the page loads. */
export function readStartupData(): StartupData {
  return startupDataSchema.parse(window.startupData);
}

export function saveSettings(settings: Settings) {
  return invoke<void>("save_settings", { settings });
}

/** Restarts STM when it has to ask for rights first. */
export function setAlwaysAdministrator(isEnabled: boolean) {
  return invoke<void>("set_always_administrator", { isEnabled });
}

export function setStartWithWindows(shouldStart: boolean) {
  return invoke<void>("set_start_with_windows", { shouldStart });
}
