// Where banners appear, a part of the desktop's one program: a surface at the top end, under the
// bar, over the windows, as wide as a banner. It never takes the keyboard, presses beside a banner
// go to what is under it, and there is no surface at all while there is no banner.
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NoticeBanner } from "./noticeBanner.tsx";
import { useBanners } from "./useBanners.ts";

//
// Style.
//

// 8 pt under the bar and from the screen's end, 8 pt between two. Around them is the room for their
// shadow, which takes no press.
const Area = tiwi(Column)`
  gap-2
  w-[384px]
  ps-4
  pe-2
  pt-2
  pb-4
  motion-resize
`;

//
// Component.
//

export const NoticeBanners: FC = () => {
  const { banners, isShown, open, expire, clear } = useBanners();

  return isShown ? (
    <ShellSurface name="banners" level="aboveAll" edge="top" align="end" keyboard="never" pointer="regions">
      <Area role="group" aria-label={t`Notification banners`} testID="banner-list">
        {banners.map(notice => (
          <NoticeBanner key={notice.id} notice={notice} testID={`banner-${notice.kind}-${notice.id}`} onOpen={open} onExpire={expire} onClear={clear} />
        ))}
      </Area>
    </ShellSurface>
  ) : null;
};
