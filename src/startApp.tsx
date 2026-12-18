import { HotkeysProvider } from "@tanstack/react-hotkeys";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createHashHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { MotionConfig } from "motion/react";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { routeTree } from "./routeTree.gen";
import { connectLiveStore } from "./state/liveStore";
import { followThemeChanges } from "./state/settingsStore";
import "./styles.css";

const queryClient = new QueryClient();
const router = createRouter({
  routeTree,
  history: createHashHistory(),
  defaultPreload: "intent",
});

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}

followThemeChanges();
connectLiveStore();

const rootElement = document.getElementById("root");
if (rootElement) {
  createRoot(rootElement).render(
    <StrictMode>
      <MotionConfig reducedMotion="user">
        <QueryClientProvider client={queryClient}>
          <HotkeysProvider>
            <RouterProvider router={router} />
          </HotkeysProvider>
        </QueryClientProvider>
      </MotionConfig>
    </StrictMode>,
  );
}
