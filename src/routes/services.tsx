import { createFileRoute } from "@tanstack/react-router";
import { ServicesScreen } from "@/lists/ServicesScreen";

export const Route = createFileRoute("/services")({ component: ServicesScreen });
