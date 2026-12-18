import { toast } from "sonner";
import { monitorApp } from "@/backend/recordings";
import { endProcesses } from "@/backend/system";
import type { AppUsage } from "@/backend/types";
import { formatBytes } from "@/formatting/formatUsage";
import type { ProcessRow } from "./processRow";

export async function endRow(row: ProcessRow) {
  try {
    await endProcesses(row.processes);
    toast(`${row.name} ended. ${formatBytes(row.memoryBytes)} freed.`);
  } catch (error) {
    toast(`${row.name} could not be ended. ${error}`);
  }
}

export async function startMonitoring(app: AppUsage) {
  try {
    await monitorApp(app);
    toast(`Monitoring ${app.name}. Stop it from the sidebar.`);
  } catch (error) {
    toast(String(error));
  }
}
