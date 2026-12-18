import { useQuery } from "@tanstack/react-query";
import { getVersion } from "@tauri-apps/api/app";
import { Download } from "lucide-react";
import { toast } from "sonner";
import { openLatestRelease } from "@/backend/updates";
import { Button } from "@/components/ui/button";
import { useSettingsStore } from "@/state/settingsStore";
import { isNewerVersion } from "./isNewerVersion";
import { findLatestVersion } from "./updateStore";

const ONE_HOUR = 60 * 60 * 1000;

/** Checks when STM opens, then hourly. Stays hidden when the check fails. */
export function UpdateNotice() {
  const checksForUpdates = useSettingsStore((state) => state.settings.checksForUpdates);
  const { data: newVersion } = useQuery({
    queryKey: ["new-version"],
    queryFn: findNewVersion,
    enabled: checksForUpdates,
    staleTime: ONE_HOUR,
    refetchInterval: ONE_HOUR,
    retry: false,
  });

  if (!checksForUpdates || !newVersion) {
    return null;
  }
  return (
    <div className="mb-1 flex flex-col gap-2.5 rounded-[14px] bg-card p-3">
      <span className="font-semibold">{newVersion} is out</span>
      <Button size="small" onClick={openDownload}>
        <Download />
        Download
      </Button>
    </div>
  );
}

async function findNewVersion() {
  const latestVersion = await findLatestVersion();
  const isNewer = latestVersion !== null && isNewerVersion(latestVersion, await getVersion());
  return isNewer ? latestVersion : null;
}

function openDownload() {
  openLatestRelease().catch((error) => toast.error(String(error)));
}
