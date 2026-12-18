import { type PointerEvent, useState } from "react";
import { cn } from "./ui/classNames";
import { useGlide } from "./useGlide";

type LineChartProps = {
  label: string;
  values: number[];
  maximum: number;
  /** Leaves room on the left until this many values have arrived. */
  capacity?: number;
  showGrid?: boolean;
  /** Moves steadily to the left between samples. */
  glides?: boolean;
  onHover?: (index: number | null) => void;
  className?: string;
};

const CHART_SIZE = 100;
const GRID_PATH = "M0 0H100M0 25H100M0 50H100M0 75H100M0 100H100";

export function LineChart({
  label,
  values,
  maximum,
  capacity = values.length,
  showGrid = false,
  glides = false,
  onHover,
  className,
}: LineChartProps) {
  const [hoveredIndex, setHoveredIndex] = useState<number | null>(null);
  const lastSlot = Math.max(capacity - 1, 1);
  const emptySlots = capacity - values.length;
  const glideRef = useGlide(values, CHART_SIZE / lastSlot, glides && hoveredIndex === null);
  const horizontalPosition = (index: number) => ((index + emptySlots) / lastSlot) * CHART_SIZE;

  const linePath = values
    .map((value, index) => {
      const height = Math.min(value / (maximum || 1), 1) * CHART_SIZE;
      return `${index === 0 ? "M" : "L"}${horizontalPosition(index)} ${CHART_SIZE - height}`;
    })
    .join("");
  const areaPath = `${linePath}V${CHART_SIZE}H${horizontalPosition(0)}Z`;

  const changeHoveredIndex = (index: number | null) => {
    setHoveredIndex(index);
    onHover?.(index);
  };

  const handlePointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const { left, width } = event.currentTarget.getBoundingClientRect();
    const slot = Math.round(((event.clientX - left) / width) * lastSlot);
    const index = slot - emptySlots;
    changeHoveredIndex(index >= 0 && index < values.length ? index : null);
  };

  return (
    <div
      className={cn("relative overflow-hidden", onHover && "cursor-crosshair", className)}
      onPointerMove={onHover && handlePointerMove}
      onPointerLeave={onHover && (() => changeHoveredIndex(null))}
    >
      {showGrid && (
        <svg
          aria-hidden
          viewBox={`0 0 ${CHART_SIZE} ${CHART_SIZE}`}
          preserveAspectRatio="none"
          className="absolute inset-0 size-full"
        >
          <path
            d={GRID_PATH}
            className="fill-none stroke-line [vector-effect:non-scaling-stroke]"
          />
        </svg>
      )}
      <svg
        ref={glideRef}
        role="img"
        aria-label={label}
        viewBox={`0 0 ${CHART_SIZE} ${CHART_SIZE}`}
        preserveAspectRatio="none"
        className="relative block size-full overflow-visible [&_path]:[vector-effect:non-scaling-stroke]"
      >
        {values.length > 1 && (
          <>
            <path d={areaPath} className="fill-hot/15" />
            <path
              d={linePath}
              strokeWidth={2}
              strokeLinejoin="round"
              className="fill-none stroke-hot"
            />
          </>
        )}
      </svg>
      {hoveredIndex !== null && hoveredIndex < values.length && (
        <div
          aria-hidden
          className="pointer-events-none absolute inset-y-0 w-px bg-foreground/60"
          style={{ left: `${horizontalPosition(hoveredIndex)}%` }}
        />
      )}
    </div>
  );
}
