import { formatNetworkSpeed, formatNetworkSpeedInBytes } from "@/formatting/formatUsage";

/** Hovering shows the speed in KB/s and MB/s. */
export function NetworkSpeed({ bitsPerSecond }: { bitsPerSecond: number }) {
  return (
    <span className="group/speed relative">
      {formatNetworkSpeed(bitsPerSecond)}
      <span
        role="tooltip"
        className="pointer-events-none absolute right-0 bottom-full z-20 mb-2 translate-y-1 whitespace-nowrap rounded-lg bg-primary px-2.5 py-1.5 font-medium text-primary-foreground opacity-0 transition-[opacity,translate] duration-150 ease-spring group-hover/speed:translate-y-0 group-hover/speed:opacity-100 group-hover/network:translate-y-0 group-hover/network:opacity-100"
      >
        {formatNetworkSpeedInBytes(bitsPerSecond)}
      </span>
    </span>
  );
}
