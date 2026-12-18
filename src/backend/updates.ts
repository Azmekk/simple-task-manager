import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";

const LATEST_RELEASE_ADDRESS =
  "https://api.github.com/repos/Azmekk/simple-task-manager/releases/latest";

// biome-ignore lint/style/useNamingConvention: the name GitHub uses
const releaseSchema = z.object({ tag_name: z.string() });

export async function fetchLatestVersion() {
  const response = await fetch(LATEST_RELEASE_ADDRESS, { cache: "no-store" });
  if (!response.ok) {
    throw new Error(`GitHub answered with ${response.status}`);
  }
  return releaseSchema.parse(await response.json()).tag_name;
}

export function openLatestRelease() {
  return invoke<void>("open_latest_release");
}
