// The desktop's notices on the canvas: the banners and the column's list as the desktop draws them, over a
// fake of the list's controller. Each of the five the desktop says by itself (T1781), an app that quit twice
// over, so that the button under its newest is there, and two that an app sent (T1832), one of them with no
// text under its title. Every value is made up.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NoticeBanner } from "./noticeBanner.tsx";
import { NoticeList } from "./noticeList.tsx";
import type { NoticeView } from "./noticeView.ts";
import { useNoticeList } from "./useNoticeList.ts";

//
// Constants.
//

const GROUP = "Desktop/Notices";

const notice = (id: number, over: Partial<NoticeView> & Pick<NoticeView, "kind" | "title" | "body">): NoticeView => ({
  id,
  app: "",
  posted: 0,
  appName: t`System`,
  icon: undefined,
  time: "9:30 AM",
  actions: [],
  isCritical: true,
  isUnread: false,
  isOpenable: false,
  ...over,
});

const QUIT = notice(1, {
  kind: "appQuit", app: "com.example.Sketch", appName: "Sketch", title: "Sketch quit unexpectedly", body: "You can open it again.",
  actions: [{ id: "open", label: "Open Again" }], isCritical: false, isUnread: true, isOpenable: true,
});
const BATTERY = notice(2, { kind: "battery", title: "Battery is low", body: "7% is left. Plug in the power adapter.", isUnread: true });
const LOW = notice(3, { kind: "spaceLow", title: "Disk space is low", body: "4.2 GB is left. Delete files you no longer need.", isCritical: false });
const OUT = notice(4, { kind: "spaceOut", title: "The disk is almost full", body: "310 MB is left. Apps may not be able to save your work." });
const CUT = notice(5, { kind: "changesLost", title: "Recent changes may be missing", body: "The computer lost power before everything was saved. Check your latest work.", time: "Tue" });
const MESSAGE = notice(7, {
  kind: "app", app: "com.example.Chat", appName: "Chat", title: "Mia", body: "Lunch at noon? The place by the river has a table outside, and Ben would come too if we are done by two.",
  isCritical: false, isUnread: true, isOpenable: true,
});
const CALL: NoticeView = { ...MESSAGE, id: 8, title: "Missed call from Ben", body: "", isUnread: false, time: "Mon" };

const BANNERS: readonly NoticeView[] = [BATTERY, MESSAGE, QUIT];
const GROUPS: readonly (readonly NoticeView[])[] = [[BATTERY], [MESSAGE], [CALL], [QUIT, { ...QUIT, id: 6, isUnread: false, time: "Mon" }], [LOW], [OUT], [CUT]];

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

// Something behind the banners, for their material to show.
const Screen = tiwi(Column)`
  items-end
  w-[480px]
  h-[420px]
  p-2
  gap-2
  rounded-xl
  bg-accent/30
`;

const Black = tiwi.view`
  w-[392px]
  h-[760px]
  p-4
  bg-black
  rounded-xl
  text-primary
`;

//
// Component.
//

const noop = () => undefined;

const Notices: FC = () => (
  <Layout>
    <Screen>
      {BANNERS.map(view => <NoticeBanner key={view.id} notice={view} testID={`banner-${view.kind}-${view.id}`} onOpen={noop} onExpire={noop} />)}
    </Screen>
    <Fakes fakes={[fake(useNoticeList, () => ({ groups: GROUPS, cleared: [], open: noop, clear: noop, remove: noop, wayIn: "end" as const }))]}>
      <Black appearance="dark">
        <NoticeList testID="notices" onOpened={noop} />
      </Black>
    </Fakes>
  </Layout>
);

export const DesktopNotices = entry("Banners and the column", () => <Notices />, { group: GROUP, padding: 24, background: "sunken" as const, size: [944, 808] });
