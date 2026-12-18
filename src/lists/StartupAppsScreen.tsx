import { useQuery } from "@tanstack/react-query";
import { listStartupApps } from "@/backend/system";
import { PageHeader } from "@/components/PageHeader";
import { SimpleCell, SimpleTable, StatusDot } from "./SimpleTable";

export function StartupAppsScreen() {
  const { data: startupApps = [], error } = useQuery({
    queryKey: ["startup-apps"],
    queryFn: listStartupApps,
  });

  return (
    <>
      <PageHeader title="Startup apps" />
      {error && <p className="text-muted">{String(error)}</p>}
      <SimpleTable columns={["Name", "Starts with Windows", "For", "Command"]}>
        {startupApps.map((startupApp) => (
          <tr key={`${startupApp.name}-${startupApp.command}`} className="group">
            <SimpleCell className="w-1/3">{startupApp.name}</SimpleCell>
            <SimpleCell>
              <StatusDot isOn={startupApp.isEnabled} label={startupApp.isEnabled ? "On" : "Off"} />
            </SimpleCell>
            <SimpleCell>{startupApp.runsForAllUsers ? "Everyone" : "You"}</SimpleCell>
            <SimpleCell className="w-2/5 text-muted">{startupApp.command}</SimpleCell>
          </tr>
        ))}
      </SimpleTable>
    </>
  );
}
