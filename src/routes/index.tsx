import { createFileRoute } from "@tanstack/react-router";
import { ProcessesScreen } from "@/processes/ProcessesScreen";

export const Route = createFileRoute("/")({ component: ProcessesScreen });
