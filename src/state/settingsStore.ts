import { toast } from "sonner";
import { create } from "zustand";
import {
  readStartupData,
  type Settings,
  type StartupData,
  saveSettings,
  setAlwaysAdministrator,
  setStartWithWindows,
} from "@/backend/settings";

export const useSettingsStore = create<StartupData>(() => readStartupData());

const systemPrefersDark = window.matchMedia("(prefers-color-scheme: dark)");

function applyTheme() {
  const { theme } = useSettingsStore.getState().settings;
  const isDark = theme === "system" ? systemPrefersDark.matches : theme === "dark";
  document.documentElement.dataset.theme = isDark ? "dark" : "light";
}

export function followThemeChanges() {
  applyTheme();
  useSettingsStore.subscribe(applyTheme);
  systemPrefersDark.addEventListener("change", applyTheme);
}

export function changeSettings(changes: Partial<Settings>) {
  const settings = { ...useSettingsStore.getState().settings, ...changes };
  useSettingsStore.setState({ settings });
  saveSettings(settings).catch((error) => toast.error(String(error)));
}

export async function changeAlwaysAdministrator(alwaysAdministrator: boolean) {
  try {
    await setAlwaysAdministrator(alwaysAdministrator);
    useSettingsStore.setState({ alwaysAdministrator });
  } catch (error) {
    toast.error(String(error));
  }
}

export async function changeStartWithWindows(startsWithWindows: boolean) {
  try {
    await setStartWithWindows(startsWithWindows);
    useSettingsStore.setState({ startsWithWindows });
  } catch (error) {
    toast.error(String(error));
  }
}
