import { createFileRoute } from "@tanstack/react-router";
import { z } from "zod";
import { RecordingsScreen } from "@/recordings/RecordingsScreen";

const searchSchema = z.object({ recording: z.number().optional().catch(undefined) });

export const Route = createFileRoute("/history")({
  validateSearch: searchSchema,
  component: RecordingsScreen,
});
