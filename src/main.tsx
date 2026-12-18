import { isTauri } from "@tauri-apps/api/core";

if (import.meta.env.DEV && !isTauri()) {
  const { installBrowserMock } = await import("./backend/browserMock");
  installBrowserMock();
}
await import("./startApp");
