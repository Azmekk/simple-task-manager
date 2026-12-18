import { getRouteApi } from "@tanstack/react-router";
import { PageHeader } from "@/components/PageHeader";
import { formatUptime } from "@/formatting/formatTime";
import { useLiveStore } from "@/state/liveStore";
import { ResourceGraph } from "./ResourceGraph";
import { ResourceList } from "./ResourceList";

const route = getRouteApi("/performance");

export function PerformanceScreen() {
  const { resource } = route.useSearch();
  const navigate = route.useNavigate();
  const uptimeSeconds = useLiveStore((state) => state.sample?.system.uptimeSeconds);

  return (
    <>
      <PageHeader title="Performance">
        {uptimeSeconds !== undefined && (
          <span className="text-muted">Running for {formatUptime(uptimeSeconds)}</span>
        )}
      </PageHeader>
      <div className="flex min-h-0 flex-1 gap-4">
        <ResourceList
          selectedId={resource}
          onSelect={(resourceId) => navigate({ search: { resource: resourceId }, replace: true })}
        />
        <ResourceGraph resourceId={resource} />
      </div>
    </>
  );
}
