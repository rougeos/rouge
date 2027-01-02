// The desktop's notices on the canvas: the banners and the column's list as the desktop draws them, over a
// fake of the list's controller. Each of the five the desktop says by itself (T1781), an app that quit twice
// over, so that the button under its newest is there, and two that an app sent (T1832), one of them with no
// text under its title. Every value is made up.
import { useRef, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Column, Row } from "@rouge-kit/components";
import { fake, Fakes, native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NoticeBanner } from "./noticeBanner.tsx";
import { NoticeList } from "./noticeList.tsx";
import { noticeView, type NoticeView } from "./noticeView.ts";
import { groupsOf, type NoticeRow } from "./rules.ts";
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

// An app's words from right to left, beside English ones (T1889).
const HEBREW = notice(9, {
  app: "com.example.Chat", title: "מאיה", body: "ארוחת צהריים ב-12:00? במקום ליד הנהר יש שולחן בחוץ, וגם בן יבוא אם נסיים עד שתיים.",
});
const ARABIC = notice(10, { app: "com.example.Chat", title: "مكالمة فائتة من سامي", body: "اتصل بي عندما تستطيع." });

const BANNERS: readonly NoticeView[] = [BATTERY, MESSAGE, QUIT];
const RIGHT_TO_LEFT: readonly NoticeView[] = [MESSAGE, HEBREW, ARABIC];
const GROUPS: readonly (readonly NoticeView[])[] = [[BATTERY], [MESSAGE], [CALL], [QUIT, EARLIER_QUIT], [LOW], [OUT], [CUT]];

// Little disk space, and almost none, as a banner says each (T3118).
const LITTLE = [
  notice(11, { kind: "spaceLow", data: JSON.stringify({ bytes: 7.4e9 }) }),
  notice(12, { kind: "spaceOut", data: JSON.stringify({ bytes: 1.3e9 }) }),
];

// What the entry "Notices come and go" starts with, newest first, and what Fill adds.
const START: readonly NoticeView[] = [BATTERY, MESSAGE, CALL, QUIT, LOW];
const many = (count: number, from: number): readonly NoticeView[] =>
  Array.from({ length: count }, (_, i) => notice(from + i, { app: `com.example.App${from + i}`, title: `Notice ${count - i}`, body: "One of many.", posted: TODAY + from + i })).reverse();

//
// Props.
//

interface NoticesProps {
  readonly banners: readonly NoticeView[];
  readonly groups: readonly (readonly NoticeView[])[];
}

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

// The end of the screen: the presses that make things happen at the left, the column at the right.
const Screenful = tiwi(Row)`
  items-start
  justify-between
  w-[912px]
  h-[776px]
  rounded-xl
  bg-accent/30
`;

const Presses = tiwi(Column)`
  items-start
  gap-2
  p-4
`;

const Side = tiwi.scroll`
  w-[392px]
  h-full
  px-4
  py-3
  bg-black
  text-primary
`;

const Desk = tiwi(Column)`
  items-end
  w-[392px]
  h-[240px]
  p-4
  gap-2
  rounded-xl
  bg-accent/30
  text-primary
`;

//
// Component.
//

const noop = () => undefined;

const Notices: FC<NoticesProps> = props => {
  const { banners, groups } = props;

  return (
    <Layout>
      <Screen>
        {banners.map(view => <NoticeBanner key={view.id} notice={view} hasKeyboard={false} testID={`banner-${view.kind}-${view.id}`} onOpen={noop} onExpire={noop} onClear={noop} />)}
      </Screen>
      <Fakes fakes={[fake(useNoticeList, () => ({ groups, open: noop, clear: noop }))]}>
        <Black appearance="dark">
          <NoticeList testID="notices" onOpened={noop} onEmptied={noop} />
        </Black>
      </Fakes>
    </Layout>
  );
};

/** The column with its presses: each one changes what the list is given, as the desktop's tables would. */
const ComingAndGoing: FC = () => {
  const [views, setViews] = useState(START);
  const [isOpen, setIsOpen] = useState(true);
  const [next, setNext] = useState(100);
  // Where the keyboard goes when the list empties, as to the column's first tile.
  const presses = useRef<HostNode>(null);
  const add = (over: Partial<NoticeRow>) => {
    setViews(now => [notice(next, { posted: TODAY + next, isSeen: 0, ...over }), ...now]);
    setNext(next + 1);
  };
  const clear = (ids: readonly number[]) => setViews(now => now.filter(view => !ids.includes(view.id)));

  return (
    <Screenful>
      <Presses ref={presses} role="none">
        <Button testID="demo-message" onPress={() => add({ app: "com.example.Chat", title: "Mia", body: `Message ${next - 99}: are you there?` })}>New message from Chat</Button>
        <Button testID="demo-disk" onPress={() => add({ kind: "changesLost" })}>New notice from System</Button>
        <Button testID="demo-sketch" onPress={() => add({ kind: "appQuit", app: "com.example.Sketch" })}>New notice from Sketch, lower down</Button>
        <Button testID="demo-first" onPress={() => clear((groupsOf(views)[0] ?? []).slice(0, 1).map(view => view.id))}>Clear the first one</Button>
        <Button testID="demo-group" onPress={() => clear(views.filter(view => view.app === "com.example.Chat").map(view => view.id))}>Clear all of Chat's</Button>
        <Button testID="demo-many" onPress={() => { setViews([...many(50, next), ...views]); setNext(next + 50); }}>Add 50</Button>
        <Button testID="demo-reset" onPress={() => setViews(START)}>Start again</Button>
        <Button testID="demo-column" onPress={() => setIsOpen(!isOpen)}>{isOpen ? "Close the column" : "Open the column"}</Button>
      </Presses>
      <Fakes fakes={[fake(useNoticeList, () => ({ groups: groupsOf(views), open: notice => clear([notice.id]), clear }))]}>
        {isOpen ? (
          <Side scrollBar appearance="dark" testID="demo-side">
            <NoticeList testID="notices" onOpened={noop} onEmptied={() => presses.current && void native.focusFirst(presses.current)} />
          </Side>
        ) : null}
      </Fakes>
    </Screenful>
  );
};

export const NoticesComeAndGo = entry("Notices come and go", () => <ComingAndGoing />, { group: GROUP, padding: 16, background: "sunken" as const, size: [944, 808] });

export const DesktopNotices = entry("Banners and the column", () => <Notices banners={BANNERS} groups={GROUPS} />, { group: GROUP, padding: 24, background: "sunken" as const, size: [944, 808] });

export const RightToLeftNotices = entry("Words from right to left, beside English", () => <Notices banners={RIGHT_TO_LEFT} groups={RIGHT_TO_LEFT.map(view => [view])} />, { group: GROUP, padding: 24, background: "sunken" as const, size: [944, 808] });

export const LittleDiskSpace = entry(
  "Little disk space",
  () => (
    <Layout>
      {(["light", "dark"] as const).map(appearance => (
        <Desk key={appearance} appearance={appearance}>
          {LITTLE.map(view => <NoticeBanner key={view.id} notice={view} hasKeyboard={false} testID={`${appearance}-${view.kind}`} onOpen={noop} onExpire={noop} onClear={noop} />)}
        </Desk>
      ))}
    </Layout>
  ),
  { group: GROUP, padding: 24, background: "sunken" as const, size: [856, 288] },
);
