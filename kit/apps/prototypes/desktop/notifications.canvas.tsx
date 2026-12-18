// Notifications and the notification center put to the owner (T203). The first entry is the whole
// screen of the desktop prototype, live: the knobs post notices, a banner leaves after its time,
// a press on it opens it, its close control dismisses it, the clock opens and closes the center
// (and Escape and a press outside close it), and clearing works. The others lay the cases side
// by side over the desktop's wallpaper: the banners one by one and three at once, then the center's
// three candidates empty, with a few, with many, grouped (a group open and closed) and with Do
// Not Disturb on. Research and reasons: kit/design/notifications.md. Every notice is made up.
import { useEffect, useRef, useState, type FC, type RefObject } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { native, type HostNode } from "@rouge-kit/react";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { NotificationCard, type NotificationCardClose } from "./notificationCard.tsx";
import { NotificationCenter, type NotificationCenterDesign } from "./notificationCenter.tsx";
import { IN_CENTER, MANY, NOTICES, SOURCES, type Notice, type NoticeKind, type NoticeSource } from "./notifications.ts";
import { strings } from "./strings.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

/** Where banners appear: A at the top end under the menu bar, B under the middle of the bar, C
 *  at the bottom end. */
type BannerPlace = "top-end" | "top-middle" | "bottom-end";

interface Banner {
  readonly key: string;
  readonly notice: Notice;
}

//
// Constants.
//

const S = strings.notifications;
const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

const BANNER_PLACES: { value: BannerPlace; label: string }[] = [
  { value: "top-end", label: "A: top end" },
  { value: "top-middle", label: "B: top middle" },
  { value: "bottom-end", label: "C: bottom end" },
];

const CENTERS: { value: NotificationCenterDesign; label: string }[] = [
  { value: "side", label: "A: side panel" },
  { value: "middle", label: "B: middle, with calendar" },
  { value: "controls", label: "C: side, with controls" },
];

const CLOSES: { value: NotificationCardClose; label: string }[] = [
  { value: "hover", label: "Under the pointer" },
  { value: "always", label: "Always" },
];

const TIMES: { value: string; label: string }[] = [
  { value: "4000", label: "4 s" },
  { value: "6000", label: "6 s (proposed)" },
  { value: "10000", label: "10 s" },
];

const POSTS: { kind: NoticeKind | "burst"; label: string }[] = [
  { kind: "message", label: "Message" },
  { kind: "event", label: "Event" },
  { kind: "download", label: "Download" },
  { kind: "update", label: "Update" },
  { kind: "battery", label: "Low battery (critical)" },
  { kind: "picture", label: "With a picture" },
  { kind: "long", label: "Long text" },
  { kind: "burst", label: "Three from one app" },
];

/** At most this many banners at once; a fourth sends the oldest to the center early. */
const MAX_BANNERS = 3;

const SCREEN_H = 900;

/** The center's height on the screen: the side panels from 8 pt under the bar to 8 pt above the
 *  screen's bottom; the middle one shorter, as GNOME's. */
const CENTER_H: Record<NotificationCenterDesign, number> = { side: SCREEN_H - 36 - 8, middle: 560, controls: SCREEN_H - 36 - 8 };

const NOTES = [
  "For the owner to choose (T203): where a notification appears and where the notices that were not acted on are kept. Each notice is one card: the app's tile, its name and the time, the title, the body cut to two lines (four in the center), a picture when it has one, and up to three actions as buttons. A press on the card opens it in its app; Reply answers in place. The research and the numbers behind every value are in kit/design/notifications.md.",
  "Banners. A: 360 pt wide, 8 pt under the menu bar and from the screen's end, as macOS. B: centered under the bar, as GNOME. C: at the bottom end, above the screen's edge and clear of the dock, as Windows. Up to three at once, listed (each whole, newest nearest the bar, or nearest the bottom in C), not stacked into a pile: a pile hides all but one and needs the pointer to fan it out. A fourth sends the oldest to the center early. A banner stays 6 s (proposed: GNOME 4 s, macOS, Windows, KDE and Android about 5 s) and while the pointer is over it, then 6 s more; a critical one (the desktop's own only) stays until answered and shows through Do Not Disturb. No banner while the center is open: the notice goes straight into it.",
  "Center. A: a floating panel at the screen's end, the height of the screen, from the clock (macOS, Windows, KDE). B: under the middle of the bar, the list beside the month and today's events, from the clock (GNOME). C: A with T193's quick controls above the list (Wi-Fi, Bluetooth, Do Not Disturb, sound, display), for the case a gathered panel is chosen there. Notices are grouped by app, newest first; a group shows its newest with a button for the rest. Clear one (its close control, or Delete), a group (its header) or all (Clear All).",
  "The keyboard: a banner never takes the focus. One desktop key (proposed: Super+N; the knob below stands in for it) moves the focus to the newest banner, or opens the center when there is none; Tab walks the banner's buttons, Escape or Delete closes it. The clock opens the center from the keyboard as any bar item; Tab walks it, Escape closes it and gives the focus back.",
  "Hover, allowed here by the owner (T203): the close control shows under the pointer and while the keyboard is in the card (the knob shows Always for comparison), and a banner waits while the pointer is over it. Both have a way without a pointer.",
];

//
// Props.
//

interface BannerSlotProps {
  readonly banner: Banner;
  readonly close: NotificationCardClose;
  readonly time: number;
  readonly focusRef: RefObject<HostNode | null>;
  readonly onExpire: () => void;
  readonly onOpen: () => void;
  readonly onClose: () => void;
  readonly onAction: (action: string, reply: string | undefined) => void;
}

interface StackProps {
  readonly place: BannerPlace;
  readonly notices: readonly Notice[];
  readonly close: NotificationCardClose;
}

interface CenterCaseProps {
  readonly caption: string;
  readonly design: NotificationCenterDesign;
  readonly notices: readonly Notice[];
  readonly openSources: readonly NoticeSource[];
  readonly isDoNotDisturb: boolean;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

const Main = tiwi(Column)`
  gap-2
`;

const Notes = tiwi(Column)`
  w-[392px]
  gap-3
`;

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const ControlLabel = tiwi.text`
  w-14
  shrink-0
  text-xs
  text-secondary
`;

const Feedback = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

// Where the banners sit on the 1440 by 900 screen (the menu bar is 28 pt).
const BannerLayer = tiwi(Column)`
  absolute
  gap-2

  ${{
    place: {
      "top-end": `
        top-[36px]
        end-2
      `,
      "top-middle": `
        top-[36px]
        start-[540px]
      `,
      "bottom-end": `
        bottom-2
        end-2
      `,
    },
  }}
`;

const CenterLayer = tiwi.view`
  absolute
`;

const Cases = tiwi(Column)`
  gap-3
`;

const CasesNote = tiwi.text`
  w-[1280px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

// The desktop prototype's wallpaper (desktop.tsx), under the cases.
const Wall = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Cards = tiwi(Row)`
  flex-wrap
  items-start
  gap-4
  p-6
`;

const Stacks = tiwi(Row)`
  items-start
  gap-6
  p-6
`;

const StackBox = tiwi(Column)`
  gap-2
`;

const StackCards = tiwi(Column)`
  gap-2
`;

const CenterRow = tiwi(Row)`
  items-start
  gap-4
  p-6
`;

const OtherRow = tiwi(Row)`
  items-start
  gap-6
`;

const CenterBox = tiwi(Column)`
  gap-2
`;

// A caption on the wallpaper: white on a dark chip, legible over its bright and dark parts.
const OnWall = tiwi.text`
  self-start
  px-2
  py-0.5
  rounded-md
  corner-continuous
  bg-black/60
  text-xs
  font-semibold
  text-white
`;

//
// Component.
//

/** A banner on the screen: it leaves after its time, which waits while the pointer is over it
 *  and starts again when it leaves; a critical one stays. */
const BannerSlot: FC<BannerSlotProps> = props => {
  const { banner, close, time, focusRef, onExpire, onOpen, onClose, onAction } = props;
  const [isOver, setIsOver] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => {
    if (!isOver && !banner.notice.isCritical) timer.current = setTimeout(onExpire, time);
    return () => clearTimeout(timer.current);
    // The time starts when the banner appears and again when the pointer leaves it.
  }, [isOver, time]);

  return (
    <NotificationCard
      notice={banner.notice}
      place="banner"
      close={close}
      isAnnounced
      focusRef={focusRef}
      testID={`banner-${banner.key}`}
      onOpen={() => { clearTimeout(timer.current); onOpen(); }}
      onClose={() => { clearTimeout(timer.current); onClose(); }}
      onAction={(a, r) => { clearTimeout(timer.current); onAction(a, r); }}
      onPointerOver={setIsOver}
    />
  );
};

const Compare: FC = () => {
  const [place, setPlace] = useState<BannerPlace>("top-end");
  const [design, setDesign] = useState<NotificationCenterDesign>("side");
  const [close, setClose] = useState<NotificationCardClose>("hover");
  const [time, setTime] = useState("6000");
  const [banners, setBanners] = useState<Banner[]>(() => [
    { key: "i1", notice: NOTICES.message },
    { key: "i2", notice: NOTICES.event },
    { key: "i3", notice: NOTICES.download },
  ]);
  const [notices, setNotices] = useState<Notice[]>(() => [NOTICES.message, { ...NOTICES.event, id: "event-0" }, { ...NOTICES.download, id: "download-0" }, ...IN_CENTER.slice(1)]);
  const [openSources, setOpenSources] = useState<NoticeSource[]>([]);
  const [isCenterOpen, setIsCenterOpen] = useState(false);
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  const [feedback, setFeedback] = useState("");
  const count = useRef(0);
  const refs = useRef(new Map<string, RefObject<HostNode | null>>());
  const refFor = (key: string) => {
    let r = refs.current.get(key);
    if (!r) { r = { current: null }; refs.current.set(key, r); }
    return r;
  };

  const dropBanner = (key: string) => setBanners(bs => bs.filter(b => b.key !== key));
  const post = (kind: NoticeKind | "burst") => {
    const kinds: NoticeKind[] = kind === "burst" ? ["burst1", "burst2", "burst3"] : [kind];
    for (const k of kinds) {
      count.current += 1;
      const key = `p${count.current}`;
      const notice: Notice = { ...NOTICES[k], id: `${NOTICES[k].id}-${key}` };
      setNotices(ns => [notice, ...ns]);
      const isQuiet = isCenterOpen || (isDoNotDisturb && !notice.isCritical);
      if (!isQuiet) setBanners(bs => [{ key, notice }, ...bs].slice(0, MAX_BANNERS));
    }
  };
  const remove = (id: string) => {
    setNotices(ns => ns.filter(n => n.id !== id));
    setBanners(bs => bs.filter(b => b.notice.id !== id));
  };
  const open = (n: Notice) => { remove(n.id); setFeedback(`Opened in ${SOURCES[n.source].name}: ${n.title}`); };
  const act = (n: Notice, action: string, reply: string | undefined) => {
    remove(n.id);
    setFeedback(reply === undefined ? `${SOURCES[n.source].name} was told: ${action}` : `Reply sent to ${n.replyTo ?? n.title}: ${reply}`);
  };
  const toggleCenter = () => { setIsCenterOpen(o => !o); setBanners([]); };
  const desktopKey = () => {
    const newest = banners[0];
    const r = newest ? refs.current.get(newest.key) : undefined;
    if (r?.current) native.focus(r.current);
    else toggleCenter();
  };
  const byId = (id: string) => notices.find(n => n.id === id);

  return (
    <Layout>
      <Main>
        <Control>
          <ControlLabel>Banner</ControlLabel>
          <SegmentedControl label="Banner" options={BANNER_PLACES} value={place} size="small" testID="notify-banner-place" onChange={setPlace} />
          <ControlLabel>Center</ControlLabel>
          <SegmentedControl label="Center" options={CENTERS} value={design} size="small" testID="notify-center-design" onChange={setDesign} />
        </Control>
        <Control>
          <ControlLabel>Close</ControlLabel>
          <SegmentedControl label="Close control" options={CLOSES} value={close} size="small" testID="notify-close" onChange={setClose} />
          <ControlLabel>Time</ControlLabel>
          <SegmentedControl label="Time" options={TIMES} value={time} size="small" testID="notify-time" onChange={setTime} />
        </Control>
        <Control>
          <ControlLabel>Post</ControlLabel>
          {POSTS.map(p => <Button key={p.kind} size="small" testID={`notify-post-${p.kind}`} onPress={() => post(p.kind)}>{p.label}</Button>)}
          <Button size="small" variant="light" testID="notify-key" onPress={desktopKey}>Super+N</Button>
        </Control>
        <Feedback testID="notify-feedback">{feedback || "Press a banner, its close control or an action; the clock opens the center."}</Feedback>
        <Screen>
          <Desktop layout="bar-and-dock" testID="notify-desktop" clock={{ isOpen: isCenterOpen, isDoNotDisturb, onPress: toggleCenter }} />
          <BannerLayer role="group" aria-label={S.banners} testID="notify-banners" $place={place}>
            {(place === "bottom-end" ? [...banners].reverse() : banners).map(b => (
              <BannerSlot
                key={b.key}
                banner={b}
                close={close}
                time={Number(time)}
                focusRef={refFor(b.key)}
                onExpire={() => dropBanner(b.key)}
                onOpen={() => open(b.notice)}
                onClose={() => dropBanner(b.key)}
                onAction={(a, r) => act(b.notice, a, r)}
              />
            ))}
          </BannerLayer>
          {isCenterOpen ? (
            <CenterLayer
              role="none"
              overlay={design === "middle"
                ? { anchor: "notify-desktop-menubar", side: "bottom", align: "center", gap: 8, modal: true }
                : { anchor: "notify-desktop-clock", side: "bottom", align: "end", gap: 12, modal: true }}
              onDismiss={() => setIsCenterOpen(false)}
            >
              <NotificationCenter
                design={design}
                notices={notices}
                openSources={openSources}
                isDoNotDisturb={isDoNotDisturb}
                close={close}
                height={CENTER_H[design]}
                testID="notify-center"
                onOpen={id => { const n = byId(id); if (n) open(n); }}
                onClear={remove}
                onClearGroup={source => setNotices(ns => ns.filter(n => n.source !== source))}
                onClearAll={() => setNotices([])}
                onToggleGroup={source => setOpenSources(os => (os.includes(source) ? os.filter(s => s !== source) : [...os, source]))}
                onDoNotDisturb={setIsDoNotDisturb}
                onAction={(id, a, r) => { const n = byId(id); if (n) act(n, a, r); }}
              />
            </CenterLayer>
          ) : null}
        </Screen>
      </Main>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const noop = () => undefined;

/** Banners side by side, as cards on the wallpaper. */
const BannerCases: FC = () => {
  const singles: { notice: Notice; close: NotificationCardClose }[] = [
    { notice: NOTICES.message, close: "always" },
    { notice: NOTICES.event, close: "always" },
    { notice: NOTICES.download, close: "always" },
    { notice: NOTICES.update, close: "always" },
    { notice: NOTICES.battery, close: "always" },
    { notice: NOTICES.picture, close: "always" },
    { notice: NOTICES.long, close: "always" },
    { notice: { ...NOTICES.burst1, actions: [] }, close: "always" },
    { notice: { ...NOTICES.message, id: "no-actions", actions: [], title: "Kai", body: "On my way." }, close: "always" },
  ];
  const w = 1280;
  const h = 500;

  return (
    <Cases>
      <CasesNote>Every kind of banner, 360 pt wide, on the popup material over the desktop's wallpaper: a message with Reply (answered in place) and Mark as Read; a calendar event; a finished download; a system notice; a critical one, the desktop's own (a red tile and edge, an alert for assistive technology, no time limit); one with a picture; a long title and body, cut to one and two lines; and two without actions. Each close control is shown here (in the first entry it shows only under the pointer, the proposal). The same card is the center's row, with four lines of body.</CasesNote>
      <Wall style={{ w, h }}>
        <Cards style={{ abs: [0, 0], w, h }}>
          {singles.map(s => (
            <NotificationCard key={s.notice.id} notice={s.notice} place="banner" close={s.close} isAnnounced testID={`case-banner-${s.notice.id}`} onOpen={noop} onClose={noop} onAction={noop} />
          ))}
        </Cards>
      </Wall>
    </Cases>
  );
};

/** Three banners at once in each place. */
const StackCases: FC = () => {
  const w = 1280;
  const h = 500;

  return (
    <Cases>
      <Caption>Three at once in each place (newest nearest the bar; in C nearest the bottom, growing upward). Listed, each whole and with its own time, not stacked into a pile.</Caption>
      <Wall style={{ w, h }}>
        <Stacks style={{ abs: [0, 0], w, h }}>
          <Stack place="top-end" notices={[NOTICES.burst3, NOTICES.burst2, NOTICES.burst1]} close="hover" />
          <Stack place="top-middle" notices={[NOTICES.event, NOTICES.download, NOTICES.message]} close="hover" />
          <Stack place="bottom-end" notices={[NOTICES.update, NOTICES.picture, NOTICES.battery]} close="hover" />
        </Stacks>
      </Wall>
    </Cases>
  );
};

const Stack: FC<StackProps> = props => {
  const { place, notices, close } = props;
  const label = BANNER_PLACES.find(p => p.value === place)?.label ?? place;
  const shown = place === "bottom-end" ? [...notices].reverse() : notices;
  return (
    <StackBox role="group" aria-label={label}>
      <OnWall>{label}</OnWall>
      <StackCards role="group" aria-label={S.banners}>
        {shown.map(n => <NotificationCard key={n.id} notice={n} place="banner" close={close} isAnnounced testID={`case-stack-${place}-${n.id}`} onOpen={noop} onClose={noop} onAction={noop} />)}
      </StackCards>
    </StackBox>
  );
};

const CenterCase: FC<CenterCaseProps> = props => {
  const { caption, design, notices, openSources, isDoNotDisturb, testID } = props;
  return (
    <CenterBox role="group" aria-label={caption}>
      <OnWall>{caption}</OnWall>
      <NotificationCenter
        design={design}
        notices={notices}
        openSources={openSources}
        isDoNotDisturb={isDoNotDisturb}
        close="hover"
        height={design === "middle" ? 560 : 860}
        testID={testID}
        onOpen={noop}
        onClear={noop}
        onClearGroup={noop}
        onClearAll={noop}
        onToggleGroup={noop}
        onDoNotDisturb={noop}
        onAction={noop}
      />
    </CenterBox>
  );
};

const SideCases: FC = () => {
  const w = 1700;
  const h = 940;
  return (
    <Wall style={{ w, h }}>
      <CenterRow style={{ abs: [0, 0], w, h }}>
        <CenterCase caption="A: a few, groups closed" design="side" notices={IN_CENTER} openSources={[]} isDoNotDisturb={false} testID="case-center-few" />
        <CenterCase caption="A: the Messages group open" design="side" notices={IN_CENTER} openSources={["messages"]} isDoNotDisturb={false} testID="case-center-open" />
        <CenterCase caption="A: many (the list scrolls)" design="side" notices={MANY} openSources={["messages", "calendar", "files"]} isDoNotDisturb={false} testID="case-center-many" />
        <CenterCase caption="A: empty, Do Not Disturb on" design="side" notices={[]} openSources={[]} isDoNotDisturb testID="case-center-empty" />
      </CenterRow>
    </Wall>
  );
};

// C stands on the canvas's own ground rather than on the wallpaper: the picture checks read a
// slider's track against the entry's background, and on the wallpaper they cannot see it.
const OtherCases: FC = () => {
  const w = 840;
  const h = 940;
  return (
    <OtherRow>
      <Wall style={{ w, h }}>
        <CenterRow style={{ abs: [0, 0], w, h }}>
          <CenterCase caption="B: under the middle of the bar, with the month and today's events" design="middle" notices={IN_CENTER} openSources={[]} isDoNotDisturb={false} testID="case-center-middle" />
        </CenterRow>
      </Wall>
      <CenterCase caption="C: the side panel with the quick controls, Do Not Disturb on" design="controls" notices={IN_CENTER} openSources={[]} isDoNotDisturb testID="case-center-controls" />
    </OtherRow>
  );
};

export const NotificationsCompare = entry("Desktop: notifications (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 1064], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const NotificationBanners = entry("Desktop: notification banners, every kind (compare)", () => <BannerCases />,
  { group: GROUP, size: [1328, 640], padding: 24, background: "sunken" });

export const NotificationStacks = entry("Desktop: notification banners, three at once in A, B and C (compare)", () => <StackCases />,
  { group: GROUP, size: [1328, 600], padding: 24, background: "sunken" });

export const NotificationCenterSides = entry("Desktop: notification center A, every case (compare)", () => <SideCases />,
  { group: GROUP, size: [1748, 988], padding: 24, background: "sunken" });

export const NotificationCenterOthers = entry("Desktop: notification center B and C (compare)", () => <OtherCases />,
  { group: GROUP, size: [1300, 988], padding: 24, background: "sunken" });
