/** Card track sizing for the virtualized Add App grid. */
export const CATALOG_CARD_MIN = 160;
export const CATALOG_CARD_GAP = 12;
export const CATALOG_CARD_HEIGHT = 168;

/** How many even 1fr columns fit in the scroller's content box. */
export function catalogColumns(innerWidth: number, min = CATALOG_CARD_MIN, gap = CATALOG_CARD_GAP): number {
  if (!Number.isFinite(innerWidth) || innerWidth <= 0) return 1;
  return Math.max(1, Math.floor((innerWidth + gap) / (min + gap)));
}
