import type { Offer } from "@rouge-kit/react";

/** Whether two offers say the same. A row whose offer says what it said is not sent again. */
export const isSameOffer = (a: Offer | null, b: Offer | null): boolean =>
  a === b || (a !== null && b !== null && a.text === b.text && isSameFiles(a.files, b.files));

const isSameFiles = (a: readonly string[] | undefined, b: readonly string[] | undefined): boolean =>
  a === b || (a !== undefined && b !== undefined && a.length === b.length && a.every((file, i) => file === b[i]));
