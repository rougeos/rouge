// A notification on screen as a banner (T203): the card, held for its time. The time starts when
// the banner appears and again when the pointer leaves it; while the pointer is over it, it waits
// (hover, named in kit/design/notifications.md: a banner must not leave from under the pointer).
// A critical one stays until answered. Used by the notification canvases (notifications.canvas.tsx,
// notificationsOnBlack.canvas.tsx).
import { useEffect, useRef, useState, type FC, type RefObject } from "react";
import type { HostNode } from "@rouge-kit/react";
import { NotificationCard, type NotificationCardControls, type NotificationCardMotion } from "./notificationCard.tsx";
import type { Notice } from "./notifications.ts";

//
// Props.
//

interface NotificationBannerProps {
  /** Its key on screen: the card's test id is `banner-<key>`. */
  readonly bannerKey: string;
  readonly notice: Notice;
  readonly controls: NotificationCardControls;
  /** How long the text's fade is beside the actions, in points. Default: the card's. */
  readonly fade?: number;
  /** Default: at once. */
  readonly motion?: NotificationCardMotion;
  /** It blurs as it fades in and out. Default: it fades alone. */
  readonly isBlurred?: boolean;
  /** How long it stays, in milliseconds. */
  readonly time: number;
  readonly focusRef: RefObject<HostNode | null>;
  readonly onExpire: () => void;
  readonly onOpen: () => void;
  readonly onClose: () => void;
  readonly onAction: (action: string, reply: string | undefined) => void;
}

//
// Component.
//

export const NotificationBanner: FC<NotificationBannerProps> = props => {
  const { bannerKey, notice, controls, fade, motion, isBlurred, time, focusRef, onExpire, onOpen, onClose, onAction } = props;
  const [isOver, setIsOver] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => {
    if (!isOver && !notice.isCritical) timer.current = setTimeout(onExpire, time);
    return () => clearTimeout(timer.current);
  }, [isOver, time]);

  return (
    <NotificationCard
      notice={notice}
      place="banner"
      controls={controls}
      fade={fade}
      motion={motion}
      isBlurred={isBlurred}
      isAnnounced
      focusRef={focusRef}
      testID={`banner-${bannerKey}`}
      onOpen={() => { clearTimeout(timer.current); onOpen(); }}
      onClose={() => { clearTimeout(timer.current); onClose(); }}
      onAction={(a, r) => { clearTimeout(timer.current); onAction(a, r); }}
      onPointerOver={setIsOver}
    />
  );
};
