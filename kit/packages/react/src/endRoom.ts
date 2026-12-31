// The room to keep free after the end of what scrolls under something laid over it: a `Banner` of
// the component library decides it, and each scrolling element under it passes it on as `endRoom`
// and `endRoomNext` (elements.ts). Undefined where nothing lies over the end. It is here so that
// `VirtualList` can read it; an app uses the library's `useBannerRoom`.
import { createContext } from "react";

export interface EndRoom {
  /** What is kept free after the content's end, in points. */
  readonly room: number;
  /** What it is about to shrink to, while the content glides there. */
  readonly next: number | undefined;
}

export const EndRoomContext = createContext<EndRoom | undefined>(undefined);
