// Where banners appear (T203): a column at the top end of the desktop, under the status items, the
// newest first. Each comes and goes on the standard's Appear (notificationCard.tsx), and what one
// pushes follows on its Resize (the owner, 2026-12-23: "The notifcation entrance on desktop is not
// the standard entrance/exit animation."). It is always there, so that the last banner has
// something to leave from, and as wide as a banner even when it holds none: a width that grew from
// nothing would carry the first banner in from the screen's edge.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Props.
//

interface NotificationBannersProps {
  /** The banners (NotificationBanner), newest first; none when there is nothing to show. */
  readonly children: ReactNode;
}

//
// Style.
//

// 8 pt under the 28 pt bar, 8 pt from the screen's end.
const Area = tiwi(Column)`
  absolute
  top-[36px]
  end-2
  gap-2
  w-[360px]
  motion-resize
`;

//
// Component.
//

export const NotificationBanners: FC<NotificationBannersProps> = props => {
  const { children } = props;
  return (
    <Area role={children ? "group" : "none"} aria-label={children ? strings.notifications.banners : undefined}>{children}</Area>
  );
};
