import { Info } from "lucide-react";
import { useId } from "react";

/** An icon that explains the label next to it on hover or keyboard focus. */
export function InfoTip({ label, text }: { label: string; text: string }) {
  const tooltipId = useId();
  return (
    <span className="group/info relative inline-flex">
      <button
        type="button"
        aria-label={label}
        aria-describedby={tooltipId}
        className="rounded-full text-muted hover:text-foreground"
      >
        <Info className="size-3.5" />
      </button>
      <span
        id={tooltipId}
        role="tooltip"
        className="pointer-events-none absolute bottom-full left-0 z-20 mb-2 w-64 translate-y-1 rounded-lg bg-primary px-2.5 py-1.5 font-medium text-primary-foreground opacity-0 transition-[opacity,translate] duration-150 ease-spring group-focus-within/info:translate-y-0 group-focus-within/info:opacity-100 group-hover/info:translate-y-0 group-hover/info:opacity-100"
      >
        {text}
      </span>
    </span>
  );
}
