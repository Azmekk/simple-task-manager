import { useRef } from "react";
import { keepRowOrder } from "./keepRowOrder";

/**
 * Stops rows from moving under the pointer while live values change.
 * A new layoutKey, such as another sort order, applies right away.
 */
export function useSteadyRowOrder<Row extends { id: string }>(
  rows: Row[],
  isHeld: boolean,
  layoutKey: string,
) {
  const lastShown = useRef({ layoutKey, rowIds: [] as string[] });
  const keepsOrder = isHeld && lastShown.current.layoutKey === layoutKey;
  const steadyRows = keepsOrder ? keepRowOrder(rows, lastShown.current.rowIds) : rows;
  lastShown.current = { layoutKey, rowIds: steadyRows.map((row) => row.id) };
  return steadyRows;
}
