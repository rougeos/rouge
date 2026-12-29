// The banners on their surface (noticeBanners.tsx), the newest first. The key that goes to what waits
// gives the surface the keyboard and puts the focus on the newest; none leaves by itself while the
// surface has it, as none does under the pointer.
import { useContext, useEffect, useRef, useState, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { addWindowSignalListener, native, SurfaceContext, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NoticeBanner } from "./noticeBanner.tsx";
import type { NoticeView } from "./noticeView.ts";
import { LEAVING_MS } from "./useBanners.ts";

//
// Props.
//

interface BannerListProps {
  readonly banners: readonly NoticeView[];
  /** How often the key has led here. */
  readonly reached: number;
  readonly onOpen: (notice: NoticeView) => void;
  readonly onExpire: (id: number) => void;
  readonly onClear: (ids: readonly number[]) => void;
}

//
// Style.
//

// As high as the surface is.
const Room = tiwi.view`
  w-[384px]
`;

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

export const BannerList: FC<BannerListProps> = props => {
  const { banners, reached, onOpen, onExpire, onClear } = props;
  const area = useRef<HostNode>(null);
  const surface = useContext(SurfaceContext);
  const height = useViewSize(area)?.height ?? 0;
  const [room, setRoom] = useState(0);
  const [hasKeyboard, setHasKeyboard] = useState(false);
  useEffect(
    () => (surface ? addWindowSignalListener(({ kind }) => { if (kind !== "shown") setHasKeyboard(kind === "focus"); }, surface) : undefined),
    [surface],
  );
  // A banner on its way out takes no place in the list, and those under it are still on theirs up: the surface,
  // which cuts what is past its edge, gets shorter once they are there.
  useEffect(() => {
    if (height >= room) {
      setRoom(height);
      return;
    }
    const timer = setTimeout(() => setRoom(height), LEAVING_MS);
    return () => clearTimeout(timer);
  }, [height, room]);
  // To the newest at each press of the key. As one is closed with the keyboard, the focus goes to its
  // neighbor by itself.
  useEffect(() => {
    if (reached > 0 && area.current) {
      void native.focusFirst(area.current);
    }
  }, [reached]);

  return (
    <Room style={{ min_h: room }}>
      <Area ref={area} role="group" aria-label={t`Notification banners`} testID="banner-list">
        {banners.map(notice => (
          <NoticeBanner key={notice.id} notice={notice} hasKeyboard={hasKeyboard} testID={`banner-${notice.kind}-${notice.id}`} onOpen={onOpen} onExpire={onExpire} onClear={onClear} />
        ))}
      </Area>
    </Room>
  );
};
