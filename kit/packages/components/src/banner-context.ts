// The room a banner takes at the end of the content it floats over (banner.tsx): what scrolls under
// it (BannerScroll, List) keeps that much free after its last line. Undefined where there is no
// Banner around. An app does not set it.
import { createContext, useContext } from "react";

export interface Room {
  /** What is kept free after the content's end, in points. */
  readonly room: number;
  /** What it is about to shrink to, while the content glides there. */
  readonly next: number | undefined;
}

export const BannerRoom = createContext<Room | undefined>(undefined);
export const useBannerRoom = () => useContext(BannerRoom);
