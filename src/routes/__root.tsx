import { createRootRoute, Outlet } from "@tanstack/react-router";
import { Toaster } from "sonner";
import { Sidebar } from "@/components/Sidebar";

export const Route = createRootRoute({ component: AppLayout });

function AppLayout() {
  return (
    <div className="flex h-screen gap-3 p-3">
      <Sidebar />
      <main className="flex min-w-0 flex-1 flex-col gap-4 rounded-[20px] bg-card p-5">
        <Outlet />
      </main>
      <Toaster
        position="bottom-right"
        toastOptions={{
          unstyled: true,
          classNames: {
            toast:
              "flex items-center gap-2 rounded-[14px] bg-primary px-4 py-3.5 font-semibold text-primary-foreground text-sm shadow-xl",
          },
        }}
      />
    </div>
  );
}
