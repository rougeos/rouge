// The room a banner takes at the end of the content it floats over (banner.tsx): what scrolls under
// it keeps that much free after its last line. `List`, `Table`, `IconGrid`, `Sidebar`,
// `VirtualList`, `DocumentEditor` and `BannerScroll` do so by themselves; an app's own scrolling
// element asks `useBannerRoom` and passes it on as `endRoom` and `endRoomNext`. Undefined where no
// Banner lies over it.
import { useContext } from "react";
import { EndRoomContext } from "@rouge-kit/react";

export const BannerRoom = EndRoomContext;
export const useBannerRoom = () => useContext(BannerRoom);
