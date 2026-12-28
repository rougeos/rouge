// The desktop's notices on the canvas: the banners and the column's list as the desktop draws them, over a
// fake of the list's controller. Each of the five the desktop says by itself (T1781), an app that quit twice
// over, so that the button under its newest is there, and two that an app sent (T1832), one of them with no
// text under its title. Every value is made up.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NoticeBanner } from "./noticeBanner.tsx";
import { NoticeList } from "./noticeList.tsx";
import { noticeView, type NoticeView } from "./noticeView.ts";
import type { NoticeRow } from "./rules.ts";
import { useNoticeList } from "./useNoticeList.ts";

//
// Constants.
//

const GROUP = "Desktop/Notices";

// The notices are made by the desktop's own `noticeView` from rows, so that their words, days and
// times are those of the language the canvas is started in.
const NOW = new Date(2026, 0, 15, 12, 0).getTime();
const TODAY = new Date(2026, 0, 15, 9, 30).getTime();
const TUESDAY = new Date(2026, 0, 13, 9, 30).getTime();
const MONDAY = new Date(2026, 0, 12, 9, 30).getTime();

const NAMES: ReadonlyMap<string, string> = new Map([["com.example.Sketch", "Sketch"], ["com.example.Chat", "Chat"]]);

const notice = (id: number, over: Partial<NoticeRow>): NoticeView => noticeView({
  id, kind: null, app: "", appKey: "", title: null, body: null, data: "{}", posted: TODAY, isSeen: 1, ...over,
}, NAMES, new Map(), NOW);

const QUIT = notice(1, { kind: "appQuit", app: "com.example.Sketch", isSeen: 0 });
const BATTERY = notice(2, { kind: "battery", data: JSON.stringify({ percent: 7 }), isSeen: 0 });
const LOW = notice(3, { kind: "spaceLow", data: JSON.stringify({ bytes: 4.2e9 }) });
const OUT = notice(4, { kind: "spaceOut", data: JSON.stringify({ bytes: 310e6 }) });
const CUT = notice(5, { kind: "changesLost", posted: TUESDAY });
const MESSAGE = notice(7, {
  app: "com.example.Chat", title: "Mia", body: "Lunch at noon? The place by the river has a table outside, and Ben would come too if we are done by two.",
  isSeen: 0,
});
const CALL = notice(8, { app: "com.example.Chat", title: "Missed call from Ben", body: "", posted: MONDAY });
const EARLIER_QUIT = notice(6, { kind: "appQuit", app: "com.example.Sketch", posted: MONDAY });

const BANNERS: readonly NoticeView[] = [BATTERY, MESSAGE, QUIT];
const GROUPS: readonly (readonly NoticeView[])[] = [[BATTERY], [MESSAGE], [CALL], [QUIT, EARLIER_QUIT], [LOW], [OUT], [CUT]];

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
      {BANNERS.map(view => <NoticeBanner key={view.id} notice={view} hasKeyboard={false} testID={`banner-${view.kind}-${view.id}`} onOpen={noop} onExpire={noop} onClear={noop} />)}
    </Screen>
    <Fakes fakes={[fake(useNoticeList, () => ({ groups: GROUPS, open: noop, clear: noop }))]}>
      <Black appearance="dark">
        <NoticeList testID="notices" onOpened={noop} />
      </Black>
    </Fakes>
  </Layout>
);

export const DesktopNotices = entry("Banners and the column", () => <Notices />, { group: GROUP, padding: 24, background: "sunken" as const, size: [944, 808] });
