import { useQuery } from "@tanstack/react-query";
import { loadAppIcon } from "@/backend/system";
import { cn } from "./ui/classNames";

type AppIconProps = { name: string; executablePath: string | null; className?: string };

/** Shows the first letter until the real icon has loaded. */
export function AppIcon({ name, executablePath, className }: AppIconProps) {
  const { data: iconAddress } = useQuery({
    queryKey: ["app-icon", executablePath],
    queryFn: () => loadAppIcon(executablePath ?? ""),
    enabled: executablePath !== null,
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: Number.POSITIVE_INFINITY,
    retry: false,
  });

  return (
    <span
      aria-hidden
      className={cn(
        "grid size-8 shrink-0 place-items-center rounded-[9px] bg-tile font-semibold transition-transform duration-250 ease-spring group-hover:scale-110",
        className,
      )}
    >
      {iconAddress ? (
        <img src={iconAddress} alt="" className="size-6" draggable={false} />
      ) : (
        name.charAt(0).toUpperCase()
      )}
    </span>
  );
}
