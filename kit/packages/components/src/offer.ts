import type { Offer } from "@rouge-kit/react";

/** Whether two offers say the same: rows made anew at each render bring new objects, and the core
 *  is sent a record again only when what it says changes. */
export const isSameOffer = (a: Offer | null, b: Offer | null): boolean => a === b || JSON.stringify(a) === JSON.stringify(b);
