import { createFileRoute } from "@tanstack/react-router";
import { StartupAppsScreen } from "@/lists/StartupAppsScreen";

export const Route = createFileRoute("/startup")({ component: StartupAppsScreen });
