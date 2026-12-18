import { createFileRoute } from "@tanstack/react-router";
import { z } from "zod";
import { PerformanceScreen } from "@/performance/PerformanceScreen";
import { RESOURCE_IDS } from "@/performance/resources";

const searchSchema = z.object({ resource: z.enum(RESOURCE_IDS).catch("cpu").default("cpu") });

export const Route = createFileRoute("/performance")({
  validateSearch: searchSchema,
  component: PerformanceScreen,
});
