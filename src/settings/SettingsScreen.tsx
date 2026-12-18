import type { ReactNode } from "react";
import { toast } from "sonner";
import { quit, restartAsAdministrator } from "@/backend/system";
import { PageHeader } from "@/components/PageHeader";
import { Button } from "@/components/ui/button";
import { SegmentedControl } from "@/components/ui/segmentedControl";
import { Switch } from "@/components/ui/switch";
import {
  changeAlwaysAdministrator,
  changeSettings,
  changeStartWithWindows,
  useSettingsStore,
} from "@/state/settingsStore";

const THEMES = [
  { value: "system", label: "Follow Windows" },
  { value: "light", label: "Day" },
  { value: "dark", label: "Night" },
] as const;

export function SettingsScreen() {
  const {
    settings,
    isAdministrator,
    startsWithWindows,
    alwaysAdministrator,
    canAlwaysBeAdministrator,
  } = useSettingsStore();

  return (
    <>
      <PageHeader title="Settings" />
      <div className="flex max-w-3xl flex-col gap-2.5">
        <SettingRow label="Appearance" hint="Follow Windows, or always use one">
          <SegmentedControl
            label="Appearance"
            options={THEMES}
            value={settings.theme}
            onChange={(theme) => changeSettings({ theme })}
            className="bg-line/50"
          />
        </SettingRow>
        <SettingRow
          label="Open with Ctrl+Shift+Esc"
          hint="Replaces the Windows shortcut. STM waits for it in the system tray."
        >
          <Switch
            aria-label="Open with Ctrl+Shift+Esc"
            checked={settings.isShortcutEnabled}
            onCheckedChange={(isShortcutEnabled) => changeSettings({ isShortcutEnabled })}
          />
        </SettingRow>
        <SettingRow label="Start with Windows" hint="Starts in the system tray, without a window">
          <Switch
            aria-label="Start with Windows"
            checked={startsWithWindows}
            onCheckedChange={changeStartWithWindows}
          />
        </SettingRow>
        <SettingRow
          label="Check for updates"
          hint="Asks GitHub for the latest version when you open STM"
        >
          <Switch
            aria-label="Check for updates"
            checked={settings.checksForUpdates}
            onCheckedChange={(checksForUpdates) => changeSettings({ checksForUpdates })}
          />
        </SettingRow>
        <SettingRow
          label="Administrator rights"
          hint={
            isAdministrator
              ? "On. STM can show network use per app and end protected apps."
              : "Needed for network use per app, for ending some apps, and for the shortcut to work while such an app is in front."
          }
        >
          {!isAdministrator && (
            <Button variant="quiet" onClick={restartWithRights}>
              Restart as administrator
            </Button>
          )}
        </SettingRow>
        <SettingRow
          label="Always run as administrator"
          hint={
            canAlwaysBeAdministrator
              ? "Windows asks you once, then STM always starts this way."
              : "Only works when STM is installed for everyone. Run the installer again to change that."
          }
        >
          <Switch
            aria-label="Always run as administrator"
            checked={alwaysAdministrator}
            disabled={!canAlwaysBeAdministrator}
            onCheckedChange={changeAlwaysAdministrator}
          />
        </SettingRow>
        <SettingRow label="Quit STM" hint="Also stops the background process and the shortcut">
          <Button variant="quiet" onClick={quit}>
            Quit
          </Button>
        </SettingRow>
      </div>
    </>
  );
}

function restartWithRights() {
  restartAsAdministrator().catch((error) => toast(String(error)));
}

type SettingRowProps = { label: string; hint: string; children: ReactNode };

function SettingRow({ label, hint, children }: SettingRowProps) {
  return (
    <section className="flex items-center gap-5 rounded-[14px] bg-tile px-4 py-3.5">
      <div className="flex-1">
        <h2 className="font-semibold">{label}</h2>
        <p className="text-muted">{hint}</p>
      </div>
      {children}
    </section>
  );
}
