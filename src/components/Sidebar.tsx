import { Link, type LinkProps } from "@tanstack/react-router";
import {
  Activity,
  ExternalLink,
  History,
  LayoutList,
  type LucideIcon,
  Power,
  Puzzle,
  Settings,
  TableProperties,
} from "lucide-react";
import { motion } from "motion/react";
import { toast } from "sonner";
import { openWindowsTaskManager } from "@/backend/system";
import { RecordingIndicator } from "@/recordings/RecordingIndicator";
import { UpdateNotice } from "@/updates/UpdateNotice";

type Screen = { path: LinkProps["to"]; label: string; icon: LucideIcon };

const SCREENS: Screen[] = [
  { path: "/", label: "Processes", icon: LayoutList },
  { path: "/performance", label: "Performance", icon: Activity },
  { path: "/history", label: "App history", icon: History },
  { path: "/startup", label: "Startup apps", icon: Power },
  { path: "/details", label: "Details", icon: TableProperties },
  { path: "/services", label: "Services", icon: Puzzle },
];

const ITEM_CLASS = "group relative flex w-full items-center gap-3 rounded-[14px] p-1.5 text-left";

export function Sidebar() {
  return (
    <nav aria-label="Screens" className="flex w-52 shrink-0 flex-col gap-1 py-1">
      {SCREENS.map((screen) => (
        <ScreenLink key={screen.path} {...screen} />
      ))}
      <div className="mt-auto flex flex-col gap-1">
        <UpdateNotice />
        <RecordingIndicator />
        <ScreenLink path="/settings" label="Settings" icon={Settings} />
        <button type="button" onClick={openTaskManager} className={ITEM_CLASS}>
          <ScreenIcon icon={ExternalLink} isActive={false} />
          Windows Task Manager
        </button>
      </div>
    </nav>
  );
}

function ScreenLink({ path, label, icon }: Screen) {
  return (
    <Link to={path} className={ITEM_CLASS} activeProps={{ className: "font-semibold" }}>
      {({ isActive }) => (
        <>
          {isActive && (
            <motion.span
              layoutId="active-screen"
              className="absolute inset-0 rounded-[14px] bg-card"
              transition={{ type: "spring", stiffness: 600, damping: 40 }}
            />
          )}
          <ScreenIcon icon={icon} isActive={isActive} />
          <span className="relative">{label}</span>
        </>
      )}
    </Link>
  );
}

function ScreenIcon({ icon: Icon, isActive }: { icon: LucideIcon; isActive: boolean }) {
  return (
    <span
      className={`relative grid size-9 shrink-0 place-items-center rounded-[11px] transition-[transform,background-color] duration-250 ease-spring group-hover:-rotate-4 group-hover:scale-110 ${
        isActive ? "bg-primary text-primary-foreground" : "bg-line"
      }`}
    >
      <Icon aria-hidden className="size-[18px]" />
    </span>
  );
}

function openTaskManager() {
  openWindowsTaskManager().catch((error) => toast.error(String(error)));
}
