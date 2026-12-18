import { useLayoutEffect, useRef } from "react";

const SAMPLE_INTERVAL = 1_000;
/** A sample is only about 10 pixels wide, so more steps would look the same and cost more. */
const STEPS_PER_SAMPLE = 20;

/** Slides a graph from its previous position to the new one while the next sample is on its way. */
export function useGlide(values: number[], slotPercent: number, isEnabled: boolean) {
  const elementRef = useRef<SVGSVGElement>(null);
  const shownValues = useRef(values);

  useLayoutEffect(() => {
    const hasNewValues = shownValues.current !== values && shownValues.current.length > 0;
    shownValues.current = values;
    const prefersStillness = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (!isEnabled || !hasNewValues || prefersStillness) {
      return;
    }
    const animation = elementRef.current?.animate(
      [{ transform: `translateX(${slotPercent}%)` }, { transform: "none" }],
      { duration: SAMPLE_INTERVAL, easing: `steps(${STEPS_PER_SAMPLE})` },
    );
    return () => animation?.cancel();
  }, [values, slotPercent, isEnabled]);

  return elementRef;
}
