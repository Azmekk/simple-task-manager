type Identified = { id: string };

/** Puts rows back in an earlier order. Closed rows drop out and new rows go last. */
export function keepRowOrder<Row extends Identified>(rows: Row[], earlierIds: string[]): Row[] {
  const positionById = new Map(earlierIds.map((id, position) => [id, position]));
  const position = (row: Row) => positionById.get(row.id) ?? earlierIds.length;
  return rows.toSorted((first, second) => position(first) - position(second));
}
