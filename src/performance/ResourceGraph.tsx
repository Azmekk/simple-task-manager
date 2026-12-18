import { useMemo, useState } from "react";
import { LineChart } from "@/components/LineChart";
import { HISTORY_SECONDS, useLiveStore } from "@/state/liveStore";
import { MemoryDetails } from "./MemoryDetails";
import { findScaleMaximum, RESOURCES, type ResourceId } from "./resources";

export function ResourceGraph({ resourceId }: { resourceId: ResourceId }) {
  const history = useLiveStore((state) => state.systemHistory);
  const [hoveredIndex, setHoveredIndex] = useState<number | null>(null);
  const resource = RESOURCES[resourceId];
  const values = useMemo(() => history.map(resource.read), [history, resource]);
  const maximum = findScaleMaximum(resource, history);
  const latest = history.at(-1);
  const shown = (hoveredIndex !== null && history[hoveredIndex]) || latest;
  const secondsAgo = hoveredIndex === null ? 0 : history.length - 1 - hoveredIndex;

  if (!latest || !shown) {
    return null;
  }

  return (
    <section className="flex min-w-0 flex-1 flex-col gap-4 rounded-2xl bg-tile p-5">
      <div className="flex flex-wrap items-baseline gap-x-3">
        <h2 className="mr-auto font-semibold text-lg">{resource.label}</h2>
        <span className="text-muted tabular-nums">
          {resource.describe?.(shown)}
          {secondsAgo > 0 && ` ${secondsAgo} s ago`}
        </span>
        <span className="font-semibold text-lg tabular-nums">{resource.format(shown)}</span>
      </div>
      <LineChart
        label={`${resource.label} over the last minute, now ${resource.format(latest)}`}
        key={resourceId}
        values={values}
        maximum={maximum}
        capacity={HISTORY_SECONDS}
        showGrid
        glides
        onHover={setHoveredIndex}
        className="min-h-40 flex-1"
      />
      <div className="flex justify-between text-muted">
        <span>60 seconds ago</span>
        <span>Top of graph: {resource.formatScale(maximum)}</span>
        <span>Now</span>
      </div>
      {resourceId === "memory" && <MemoryDetails memory={latest.memory} />}
    </section>
  );
}
