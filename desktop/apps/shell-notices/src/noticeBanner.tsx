// A notice as a banner, held for its time. The time starts when the banner appears and again when
// the pointer leaves it; while the pointer is over it, it waits (hover, named in
// kit/design/notifications.md: a banner must not leave from under the pointer), and while the banners
// have the keyboard. A critical one stays until answered.
import { useEffect, useState, type FC } from "react";
import { NoticeCard } from "./noticeCard.tsx";
import { NoticeTile } from "./noticeTile.tsx";
import type { NoticeView } from "./noticeView.ts";

//
// Constants.
//

/** How long a banner stands, in milliseconds (the proposal, section 3). */
export const BANNER_MS = 6000;

//
// Props.
//

interface NoticeBannerProps {
  readonly notice: NoticeView;
  /** The banners' surface has the keyboard. */
  readonly hasKeyboard: boolean;
  readonly testID: string;
  readonly onOpen: (notice: NoticeView) => void;
  /** Its time is over, or the person closed it: it leaves the screen and stays in the column. */
  readonly onExpire: (id: number) => void;
  /** Not Now: it is gone for good. */
  readonly onClear: (ids: readonly number[]) => void;
}

//
// Component.
//

export const NoticeBanner: FC<NoticeBannerProps> = props => {
  const { notice, hasKeyboard, testID, onOpen, onExpire, onClear } = props;
  const [isOver, setIsOver] = useState(false);
  useEffect(() => {
    if (isOver || hasKeyboard || notice.isCritical) {
      return;
    }
    const timer = setTimeout(() => onExpire(notice.id), BANNER_MS);
    return () => clearTimeout(timer);
  }, [isOver, hasKeyboard, notice.id, notice.isCritical]);

  return (
    <NoticeCard
      appName={notice.appName}
      title={notice.title}
      body={notice.body}
      time={notice.time}
      tile={<NoticeTile kind={notice.kind} icon={notice.icon} isCritical={notice.isCritical} />}
      actions={notice.actions}
      place="banner"
      isOverDesktop
      controls="hover"
      motion="both"
      isAnnounced
      isCritical={notice.isCritical}
      isUnread={false}
      isKeyboardAway={!hasKeyboard}
      testID={testID}
      onOpen={notice.isOpenable ? () => onOpen(notice) : undefined}
      onClose={() => onExpire(notice.id)}
      onAction={id => (id === "dismiss" ? onClear([notice.id]) : onOpen(notice))}
      onPointerOver={setIsOver}
    />
  );
};
