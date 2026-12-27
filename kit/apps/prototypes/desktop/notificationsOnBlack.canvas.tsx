// Notifications and controls on black (T203 and T225), as the owner approved them on 2026-12-26
// (D207, D210): on the desktop with the black menu bar and the rounded area under it (T133), the
// controls and the notifications sit straight on the black at the screen's end, shown by cropping
// the rounded area from its end edge; banners at the top end, under the status items. The
// wallpaper, the windows and the dock do not move: the area's edge moves in and clips them. The
// first entry is live; the others hold the cases. The research and the reasons:
// kit/design/notifications.md, sections 11, 13, 14 and 15. Every notice is made up.
import { useEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { native, type HostNode } from "@rouge-kit/react";
import { Button, Column, Row } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { NotificationBanner } from "./notificationBanner.tsx";
import { NotificationBanners } from "./notificationBanners.tsx";
import type { NotificationCardControls } from "./notificationCard.tsx";
import { NotificationCenter } from "./notificationCenter.tsx";
import { QuickControls } from "./quickControls.tsx";
import { IN_CENTER, MANY, NOTICES, SOURCES, type Notice, type NoticeKind, type NoticeSource } from "./notifications.ts";
import { barFrame, type BarMetrics, type CornerChoice } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

interface Banner {
  readonly key: string;
  readonly notice: Notice;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

/** The screen's corners in every entry: T133's 16 pt. */
const CORNER: CornerChoice = "r16";

/** The bar's metrics, as the desktop entries measure them (desktop.canvas.tsx). */
const bar = (w: number): BarMetrics => ({ w, h: 28, pad: 16, firstH: 18, lastH: 18 });

/** The column's width, fixed: a 360 pt notice, as wide as a banner, and 16 pt each side (the
 *  owner, 2026-12-21: "we won't allow resizing this panel"). */
const WIDTH = 392;

const POSTS: { kind: NoticeKind | "burst"; label: string }[] = [
  { kind: "message", label: "Message" },
  { kind: "event", label: "Event" },
  { kind: "battery", label: "Low battery (critical)" },
  { kind: "burst", label: "Three from one app" },
];

const MAX_BANNERS = 3;
const BANNER_TIME = 6000;

const NOTES = [
  "The design as the owner approved it on 2026-12-26 (T203, T225; D207, D210). Its values, and the owner's words for each: kit/design/notifications.md, section 15.",
  "The clock opens the column. Super+N moves the focus to the newest banner, or opens the column when there is none; the button stands in for the key. Escape, or a press anywhere on the desktop, closes the column, and that press reaches nothing under it.",
  "The rounded area's edge moves in by the column's width, 392 pt. The wallpaper, the windows and the dock stay where they are and are clipped.",
  "The Control Center comes first, then the notifications, in one scroll the column's whole height. The focus goes to the first tile.",
  "A notice is laid out exactly as its banner; only the material differs. Its close control and its actions show in its corners, under the pointer or while the keyboard is in it. Nothing moves, and the text under them fades out.",
  "An app's notices have no header of their own. The newest shows, and a button under it shows the others.",
  "Everything moves on the standard motion (D229) and blurs as it fades. The edge takes 0.4 s in and 0.3 s back; the column's content follows it by 40 ms. A banner comes and goes in its place, and what a notice or a banner pushes follows.",
  "The tiles alone, their states and their menus: \"Desktop: Control Center\" and the two entries after it.",
];

//
// Props.
//

interface SceneProps {
  readonly screenW: number;
  readonly screenH: number;
  readonly isOpen: boolean;
  /** Files alone (a narrow screen, where Messages would reach past the screen's edge). */
  readonly isFilesAlone: boolean;
  readonly controls: NotificationCardControls;
  readonly banners: ReactNode;
  readonly notices: readonly Notice[];
  readonly openSources: readonly NoticeSource[];
  readonly isDoNotDisturb: boolean;
  readonly clockRef?: RefObject<HostNode | null>;
  readonly panelRef?: RefObject<HostNode | null>;
  readonly tilesRef?: RefObject<HostNode | null>;
  readonly testID: string;
  readonly onToggle: () => void;
  readonly onClose: () => void;
  /** The column's content has come in: the focus may move into it. */
  readonly onReveal?: () => void;
  readonly onOpenNotice: (id: string) => void;
  readonly onClear: (id: string) => void;
  readonly onClearGroup: (source: NoticeSource) => void;
  readonly onClearAll: () => void;
  readonly onToggleGroup: (source: NoticeSource) => void;
  readonly onDoNotDisturb: (isOn: boolean) => void;
  readonly onAction: (id: string, action: string, reply: string | undefined) => void;
}

interface CaseProps {
  readonly caption: string;
  readonly screenW?: number;
  readonly screenH?: number;
  readonly isOpen: boolean;
  /** "shown": the controls drawn as under the pointer, for a still picture. */
  readonly controls?: NotificationCardControls;
  readonly banners?: readonly Notice[];
  readonly notices?: readonly Notice[];
  readonly openSources?: readonly NoticeSource[];
  readonly isDoNotDisturb?: boolean;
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
  text-secondary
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

const ScreenBox = tiwi.view`
  relative
  overflow-hidden
`;

const ScreenContent = tiwi.view`
  relative
`;

const CaseBox = tiwi(Column)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

/** The screen: the desktop cropped (or not) with the column on its black, and the banners. */
const Scene: FC<SceneProps> = props => {
  const {
    screenW, screenH, isOpen, isFilesAlone, controls, banners,
    notices, openSources, isDoNotDisturb, clockRef, panelRef, tilesRef, testID,
    onToggle, onClose, onReveal, onOpenNotice, onClear, onClearGroup, onClearAll, onToggleGroup, onDoNotDisturb, onAction,
  } = props;
  // The bar's first and last ink 16 pt from the screen's ends, as the menu bar settled it (T430),
  // not moved in to clear the screen's corner as the black bar of T133 does.
  const frame = { ...barFrame(CORNER, "black", bar(screenW))!, ps: 16, pe: 16 };
  const panel = (
    <NotificationCenter
      design="column"
      notices={notices}
      openSources={openSources}
      isDoNotDisturb={isDoNotDisturb}
      noticeControls={controls}
      quickControls={<QuickControls isDoNotDisturb={isDoNotDisturb} tilesRef={tilesRef} testID={`${testID}-cc`} onDoNotDisturb={onDoNotDisturb} />}
      height={screenH - frame.h}
      testID={`${testID}-panel`}
      focusRef={panelRef}
      onEscape={onClose}
      onOpen={onOpenNotice}
      onClear={onClear}
      onClearGroup={onClearGroup}
      onClearAll={onClearAll}
      onToggleGroup={onToggleGroup}
      onDoNotDisturb={onDoNotDisturb}
      onAction={onAction}
    />
  );
  const desktop = (
    <ScreenContent role="none" style={{ w: screenW, h: screenH }}>
      <Desktop
        layout="bar-and-dock"
        initialFocus={isFilesAlone ? "files" : "messages"}
        showsFocusedOnly={isFilesAlone}
        barFrame={frame}
        clock={{ isOpen, isDoNotDisturb, hasControls: true, focusRef: clockRef, onPress: onToggle }}
        crop={{
          width: WIDTH,
          isOpen,
          screenWidth: screenW,
          screenHeight: screenH,
          panel,
          onReveal,
          onDesktopPress: onClose,
        }}
        testID={testID}
      />
      <NotificationBanners>{isOpen ? undefined : banners}</NotificationBanners>
    </ScreenContent>
  );

  return (
    <ScreenBox role="none" style={{ w: screenW, h: screenH }}>
      <ScreenMask corner={CORNER} w={screenW} h={screenH}>{desktop}</ScreenMask>
    </ScreenBox>
  );
};

const Live: FC = () => {
  const [isOpen, setIsOpen] = useState(true);
  const [notices, setNotices] = useState<Notice[]>(() => [...IN_CENTER]);
  const [openSources, setOpenSources] = useState<NoticeSource[]>([]);
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  const [banners, setBanners] = useState<Banner[]>([]);
  const [feedback, setFeedback] = useState("");
  const [shouldFocusPanel, setShouldFocusPanel] = useState(false);
  const [revealed, setRevealed] = useState(0);
  const count = useRef(0);
  const clockRef = useRef<HostNode | null>(null);
  const panelRef = useRef<HostNode | null>(null);
  const tilesRef = useRef<HostNode | null>(null);
  const bannerRefs = useRef(new Map<string, RefObject<HostNode | null>>());
  const refFor = (key: string) => {
    let ref = bannerRefs.current.get(key);
    if (!ref) { ref = { current: null }; bannerRefs.current.set(key, ref); }
    return ref;
  };

  // The column takes the focus when it opens, at its top, the first tile; it goes back to the
  // clock when the column closes from inside. The content is there once it has come in.
  useEffect(() => {
    if (isOpen && shouldFocusPanel && tilesRef.current) { native.focus(tilesRef.current); setShouldFocusPanel(false); }
  }, [isOpen, shouldFocusPanel, revealed]);
  const open = () => { setIsOpen(true); setBanners([]); setShouldFocusPanel(true); };
  const close = (shouldRestore: boolean) => {
    setIsOpen(false);
    if (shouldRestore && clockRef.current) native.focus(clockRef.current);
  };
  const toggle = () => (isOpen ? close(true) : open());

  const post = (kind: NoticeKind | "burst") => {
    const kinds: NoticeKind[] = kind === "burst" ? ["burst1", "burst2", "burst3"] : [kind];
    for (const k of kinds) {
      count.current += 1;
      const key = `p${count.current}`;
      const notice: Notice = { ...NOTICES[k], id: `${NOTICES[k].id}-${key}` };
      setNotices(ns => [notice, ...ns]);
      if (!isOpen && (!isDoNotDisturb || notice.isCritical)) setBanners(bs => [{ key, notice }, ...bs].slice(0, MAX_BANNERS));
    }
  };
  const remove = (id: string) => { setNotices(ns => ns.filter(n => n.id !== id)); setBanners(bs => bs.filter(b => b.notice.id !== id)); };
  const byId = (id: string) => notices.find(n => n.id === id);
  const opened = (n: Notice | undefined) => { if (n) { remove(n.id); setFeedback(`Opened in ${SOURCES[n.source].name}: ${n.title}`); } };
  const acted = (n: Notice | undefined, action: string, reply: string | undefined) => {
    if (!n) return;
    remove(n.id);
    setFeedback(reply === undefined ? `${SOURCES[n.source].name} was told: ${action}` : `Reply sent to ${n.replyTo ?? n.title}: ${reply}`);
  };
  const desktopKey = () => {
    const newest = banners[0];
    const ref = newest ? bannerRefs.current.get(newest.key) : undefined;
    if (ref?.current) native.focus(ref.current);
    else toggle();
  };

  return (
    <Layout>
      <Main>
        <Control>
          <ControlLabel>Post</ControlLabel>
          {POSTS.map(p => <Button key={p.kind} size="small" testID={`nb-post-${p.kind}`} onPress={() => post(p.kind)}>{p.label}</Button>)}
          <Button size="small" variant="light" testID="nb-key" onPress={desktopKey}>Super+N</Button>
        </Control>
        <Feedback testID="nb-feedback">{feedback || "The clock opens the column; Escape, or a press anywhere on the desktop, closes it."}</Feedback>
        <Scene
          screenW={1440}
          screenH={900}
          isOpen={isOpen}
          isFilesAlone={false}
          controls="hover"
          banners={banners.length ? banners.map(b => (
            <NotificationBanner
              key={b.key}
              bannerKey={b.key}
              notice={b.notice}
              controls="hover"
              motion="both"
              time={BANNER_TIME}
              focusRef={refFor(b.key)}
              onExpire={() => setBanners(bs => bs.filter(x => x.key !== b.key))}
              onOpen={() => opened(b.notice)}
              onClose={() => setBanners(bs => bs.filter(x => x.key !== b.key))}
              onAction={(a, rep) => acted(b.notice, a, rep)}
            />
          )) : undefined}
          notices={notices}
          openSources={openSources}
          isDoNotDisturb={isDoNotDisturb}
          clockRef={clockRef}
          panelRef={panelRef}
          tilesRef={tilesRef}
          testID="nb"
          onToggle={toggle}
          onClose={() => close(false)}
          onReveal={() => setRevealed(n => n + 1)}
          onOpenNotice={id => opened(byId(id))}
          onClear={remove}
          onClearGroup={source => setNotices(ns => ns.filter(n => n.source !== source))}
          onClearAll={() => setNotices([])}
          onToggleGroup={source => setOpenSources(os => (os.includes(source) ? os.filter(s => s !== source) : [...os, source]))}
          onDoNotDisturb={setIsDoNotDisturb}
          onAction={(id, a, rep) => acted(byId(id), a, rep)}
        />
      </Main>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const noop = () => undefined;

/** One case, still: the scene with fixed state. */
const Case: FC<CaseProps> = props => {
  const {
    caption, screenW = 1440, screenH = 900, isOpen, controls = "hover", banners = [], notices = IN_CENTER, openSources = [], isDoNotDisturb = false,
  } = props;
  return (
    <CaseBox>
      <Caption>{caption}</Caption>
      <Scene
        screenW={screenW}
        screenH={screenH}
        isOpen={isOpen}
        isFilesAlone={screenW < 1440}
        controls={controls}
        banners={banners.length ? banners.map(n => (
          <NotificationBanner key={n.id} bannerKey={`case-${n.id}`} notice={n} controls={controls} time={600000} focusRef={{ current: null }} onExpire={noop} onOpen={noop} onClose={noop} onAction={noop} />
        )) : undefined}
        notices={notices}
        openSources={openSources}
        isDoNotDisturb={isDoNotDisturb}
        testID="nbc"
        onToggle={noop}
        onClose={noop}
        onOpenNotice={noop}
        onClear={noop}
        onClearGroup={noop}
        onClearAll={noop}
        onToggleGroup={noop}
        onDoNotDisturb={noop}
        onAction={noop}
      />
    </CaseBox>
  );
};

const OPTIONS = { group: GROUP, size: [1488, 980] as [number, number], padding: 24, background: "sunken" as const, db: FIXTURE, now: NOW };

export const OnBlackLive = entry("Desktop: notifications and controls on black", () => <Live />,
  { ...OPTIONS, size: [1904, 1120] });

export const OnBlackClosed = entry("Desktop: notifications and controls on black, closed, a banner", () => (
  <Case caption="Closed: the full rounded area, one banner at its top end." isOpen={false} banners={[NOTICES.message]} />
), OPTIONS);

export const OnBlackFew = entry("Desktop: notifications and controls on black, open with a few", () => (
  <Case caption="Open, controls first, straight on the black: the area cropped from its end; Messages, partly under the crop, is clipped where it was. The Control Center's tiles on top; an app's newest notice, and a button under it for the rest; a dot for the two not yet seen." isOpen />
), OPTIONS);

export const OnBlackControlsShown = entry("Desktop: notifications and controls on black, controls shown", () => (
  <Case caption="The controls as the pointer or the keyboard shows them, on every notice at once for this picture: the close control and the actions as buttons, one press each; and on a banner in the area." isOpen={false} controls="shown" banners={[NOTICES.message]} />
), OPTIONS);

export const OnBlackControlsShownOpen = entry("Desktop: notifications and controls on black, open, controls shown", () => (
  <Case caption="Open, the controls of every notice shown as under the pointer, for this picture." isOpen controls="shown" />
), OPTIONS);

export const OnBlackMany = entry("Desktop: notifications and controls on black, open with many", () => (
  <Case caption="Many notices: the column scrolls as one, the controls with the notices, its ends fading." isOpen notices={MANY} openSources={["messages", "calendar", "files"]} />
), OPTIONS);

export const OnBlackQuiet = entry("Desktop: notifications and controls on black, Do Not Disturb", () => (
  <Case caption="Do Not Disturb on: its tile, its mark before the clock, and the line at the column's end." isOpen isDoNotDisturb />
), OPTIONS);

export const OnBlackNarrow = entry("Desktop: notifications and controls on black, a 1280 by 800 screen", () => (
  <Case caption="A 1280 by 800 screen: the 392 pt column, nearly a third of the width, leaves the area 888 pt; Files alone, its end under the crop." screenW={1280} screenH={800} isOpen />
), { ...OPTIONS, size: [1328, 880] });
