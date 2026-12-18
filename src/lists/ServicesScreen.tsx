import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { listServices } from "@/backend/system";
import { PageHeader } from "@/components/PageHeader";
import { SearchField } from "@/components/SearchField";
import { SimpleCell, SimpleTable, StatusDot } from "./SimpleTable";

export function ServicesScreen() {
  const [searchText, setSearchText] = useState("");
  const { data: services = [], error } = useQuery({
    queryKey: ["services"],
    queryFn: listServices,
    refetchInterval: 5_000,
  });
  const search = searchText.trim().toLowerCase();
  const shownServices = services.filter((service) =>
    `${service.name} ${service.displayName}`.toLowerCase().includes(search),
  );

  return (
    <>
      <PageHeader title="Services">
        <SearchField placeholder="Search services" value={searchText} onChange={setSearchText} />
      </PageHeader>
      {error && <p className="text-muted">{String(error)}</p>}
      <SimpleTable columns={["Service", "Description", "PID", "Status"]}>
        {shownServices.map((service) => (
          <tr key={service.name} className="group">
            <SimpleCell className="w-1/4">{service.name}</SimpleCell>
            <SimpleCell className="w-1/2">{service.displayName}</SimpleCell>
            <SimpleCell>{service.processId}</SimpleCell>
            <SimpleCell>
              <StatusDot
                isOn={service.isRunning}
                label={service.isRunning ? "Running" : "Stopped"}
              />
            </SimpleCell>
          </tr>
        ))}
      </SimpleTable>
    </>
  );
}
