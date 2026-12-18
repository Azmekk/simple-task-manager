import { createFileRoute } from "@tanstack/react-router";
import { DetailsScreen } from "@/processes/DetailsScreen";

export const Route = createFileRoute("/details")({ component: DetailsScreen });
