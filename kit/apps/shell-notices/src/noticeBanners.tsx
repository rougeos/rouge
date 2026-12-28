// Where banners appear, a part of the desktop's one program: a surface at the top end, under the
// bar, over the windows, as wide as a banner. It never takes the keyboard by itself: the compositor
// gives it, at Control-Command-N. Presses beside a banner go to what is under it, and there is no
// surface at all while there is no banner.
import type { FC } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { BannerList } from "./bannerList.tsx";
import { useBanners } from "./useBanners.ts";

//
// Component.
//

export const NoticeBanners: FC = () => {
  const { banners, isShown, reached, open, expire, clear } = useBanners();

  return isShown ? (
    <ShellSurface name="banners" level="aboveAll" edge="top" align="end" keyboard="never" pointer="regions">
      <BannerList banners={banners} reached={reached} onOpen={open} onExpire={expire} onClear={clear} />
    </ShellSurface>
  ) : null;
};
