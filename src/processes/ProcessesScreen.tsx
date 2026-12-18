import { useDebouncedValue } from "@tanstack/react-pacer";
import { useMemo, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { SearchField } from "@/components/SearchField";
import { SegmentedControl } from "@/components/ui/segmentedControl";
import { ResourceTiles } from "@/performance/ResourceTiles";
import { useLiveStore } from "@/state/liveStore";
import { ProcessTable } from "./ProcessTable";
import { createAppRow } from "./processRow";

const FILTERS = [
  { value: "all", label: "All" },
  { value: "apps", label: "Apps" },
  { value: "background", label: "Background" },
] as const;

type Filter = (typeof FILTERS)[number]["value"];

export function ProcessesScreen() {
  const sample = useLiveStore((state) => state.sample);
  const [filter, setFilter] = useState<Filter>("all");
  const [searchText, setSearchText] = useState("");
  const [appliedSearch] = useDebouncedValue(searchText, { wait: 80 });

  const rows = useMemo(() => {
    const apps = sample?.apps ?? [];
    return apps
      .filter((app) => filter === "all" || app.hasWindow === (filter === "apps"))
      .map(createAppRow);
  }, [sample, filter]);

  return (
    <>
      <PageHeader title="Processes">
        <SegmentedControl label="Show" options={FILTERS} value={filter} onChange={setFilter} />
        <SearchField placeholder="Name or PID" value={searchText} onChange={setSearchText} />
      </PageHeader>
      <ResourceTiles />
      {sample && (
        <ProcessTable
          rows={rows}
          searchText={appliedSearch}
          hasAppNetworkUsage={sample.hasAppNetworkUsage}
        />
      )}
    </>
  );
}
