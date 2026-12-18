import { Link } from "@tanstack/react-router";
import { NetworkSpeed } from "@/components/NetworkSpeed";
import { useLiveStore } from "@/state/liveStore";
import { findScaleMaximum, RESOURCE_IDS, RESOURCES, type ResourceId } from "./resources";

/** A row of totals. Each one opens its graph. */
export function ResourceTiles() {
  return (
    <div className="grid grid-cols-[1fr_1.4fr_1fr_1.1fr_1fr] gap-2.5">
      {RESOURCE_IDS.map((resourceId) => (
        <ResourceTile key={resourceId} resourceId={resourceId} />
      ))}
    </div>
  );
}

function ResourceTile({ resourceId }: { resourceId: ResourceId }) {
  const history = useLiveStore((state) => state.systemHistory);
  const resource = RESOURCES[resourceId];
  const latest = history.at(-1);
  const filledPercent = latest
    ? (resource.read(latest) / findScaleMaximum(resource, history)) * 100
    : 0;

  return (
    <Link
      to="/performance"
      search={{ resource: resourceId }}
      className="group/network flex flex-col gap-2 rounded-[14px] bg-tile px-3.5 py-3 transition-[translate,box-shadow] duration-200 ease-spring hover:-translate-y-0.5 hover:shadow-lg"
    >
      <span className="flex flex-wrap justify-between gap-x-2">
        <span className="text-muted">{resource.label}</span>
        <strong className="whitespace-nowrap font-semibold tabular-nums">
          {latest && resourceId === "network" && (
            <NetworkSpeed bitsPerSecond={latest.networkBitsPerSecond} />
          )}
          {latest && resourceId !== "network" && resource.format(latest)}
        </strong>
      </span>
      <span className="mt-auto h-1.5 overflow-hidden rounded-full bg-line">
        <span className="block h-full rounded-full bg-hot" style={{ width: `${filledPercent}%` }} />
      </span>
    </Link>
  );
}
