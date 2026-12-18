import { toast } from "sonner";
import { startRecording, stopRecording } from "@/backend/recordings";

export async function beginRecording() {
  try {
    await startRecording();
    toast("Recording. You can close the window, it keeps going.");
  } catch (error) {
    toast(String(error));
  }
}

/** Returns the id of the saved recording. */
export async function finishRecording() {
  try {
    return await stopRecording();
  } catch (error) {
    toast(String(error));
    return null;
  }
}
