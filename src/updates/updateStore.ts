import { z } from "zod";
import { create } from "zustand";
import { persist } from "zustand/middleware";
import { fetchLatestVersion } from "@/backend/updates";
import { canCheckAgain, keepLastHour } from "./checkLimit";

const savedStateSchema = z.object({
  checkTimes: z.array(z.number()),
  latestVersion: z.string().nullable(),
});

type UpdateState = z.infer<typeof savedStateSchema>;

/** Saved between opens, because each one starts with an empty page. */
const useUpdateStore = create<UpdateState>()(
  persist((): UpdateState => ({ checkTimes: [], latestVersion: null }), {
    name: "update-checks",
    merge: (savedState, currentState) =>
      savedStateSchema.safeParse(savedState).data ?? currentState,
  }),
);

/** Uses the last known version once the hourly limit is reached. */
export async function findLatestVersion() {
  const { checkTimes, latestVersion } = useUpdateStore.getState();
  const now = Date.now();
  if (!canCheckAgain(checkTimes, now)) {
    return latestVersion;
  }
  useUpdateStore.setState({ checkTimes: [...keepLastHour(checkTimes, now), now] });
  const newestVersion = await fetchLatestVersion();
  useUpdateStore.setState({ latestVersion: newestVersion });
  return newestVersion;
}
