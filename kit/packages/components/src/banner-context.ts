// The room a banner takes at the end of the content it floats over (banner.tsx): what scrolls under
// it (BannerScroll, List) keeps that much free after its last line. Undefined where there is no
// Banner around. An app does not set it.
import { createContext, useContext } from "react";

export const BannerRoom = createContext<number | undefined>(undefined);
export const useBannerRoom = () => useContext(BannerRoom);
