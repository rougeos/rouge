// Notifications and controls on black (T225), a new candidate after the owner saw T203's: on the
// desktop with the black menu bar and the rounded area under it (T133), the controls and the
// notifications sit on the black at the screen's end, shown by cropping the rounded area from its
// end edge. The wallpaper, the windows and the dock do not move: the area's edge moves in and
// clips them. The first entry is live, with a switch for each choice that is the owner's; the
// others hold the cases. The research and the reasons: kit/design/notifications.md, section 11.
// Every notice is made up.
import { useEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { native, type HostNode } from "@rouge-kit/react";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { NotificationBanner } from "./notificationBanner.tsx";
import { NotificationCenter } from "./notificationCenter.tsx";
import { IN_CENTER, MANY, NOTICES, SOURCES, type Notice, type NoticeKind, type NoticeSource } from "./notifications.ts";
import { barFrame, cornerRadius, type BarMetrics, type CornerChoice } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { strings } from "./strings.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Motion = "none" | "slide";
type Edge = "same" | "larger" | "square";
type BannerPlace = "area" | "bay";

interface Banner {
  readonly key: string;
  readonly notice: Notice;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

/** The screen's corners in every entry of this candidate: T133's 16 pt. */
const CORNER: CornerChoice = "r16";

/** The bar's metrics, as the desktop entries measure them (desktop.canvas.tsx). */
const bar = (w: number): BarMetrics => ({ w, h: 28, pad: 16, firstH: 18, lastH: 18 });

/** The edge's slide when motion is chosen: 0.22 s, no bounce, the renderer's spring. */
const SLIDE: [number, number] = [0.22, 0];

const WIDTHS: { value: string; label: string }[] = [
  { value: "320", label: "320" },
  { value: "360", label: "360 (proposed)" },
  { value: "400", label: "400" },
];

const EDGES: { value: Edge; label: string }[] = [
  { value: "same", label: "As the other corners" },
  { value: "larger", label: "Larger" },
  { value: "square", label: "Square" },
];

const MOTIONS: { value: Motion; label: string }[] = [
  { value: "none", label: "None" },
  { value: "slide", label: "Slide, 0.22 s" },
];

const ORDERS: { value: string; label: string }[] = [
  { value: "controls", label: "Controls first (proposed)" },
  { value: "notices", label: "Notifications first" },
];

const DOCKS: { value: string; label: string }[] = [
  { value: "stays", label: "Stays" },
  { value: "centers", label: "Centers in what remains" },
];

const BANNERS: { value: BannerPlace; label: string }[] = [
  { value: "area", label: "A, in the area" },
  { value: "bay", label: "On black, a bay from the bar" },
];

const CORNERS: { value: string; label: string }[] = [
  { value: "on", label: "Rounded" },
  { value: "off", label: "Square" },
];

const POSTS: { kind: NoticeKind | "burst"; label: string }[] = [
  { kind: "message", label: "Message" },
  { kind: "event", label: "Event" },
  { kind: "battery", label: "Low battery (critical)" },
  { kind: "burst", label: "Three from one app" },
];

const MAX_BANNERS = 3;
const BANNER_TIME = 6000;

const NOTES = [
  "For the owner to judge (T225), after T203: on the desktop with the black menu bar (T133), the controls and the notifications sit on the black at the screen's end. Opening them crops the rounded area from its end edge: the edge, with its two corners, moves in by the panel's width; the wallpaper, the windows and the dock stay exactly where they are and are clipped. The black that appears is one with the bar. The clock opens and closes it, and so does Super+N (the button stands in for the key); Escape inside it, or a press on the desktop's background, closes it. A press on a window's visible part goes to the window and leaves the panel open.",
  "On the black: two cards, the quick controls (T193) and the notifications (T203), grouped by app, with Clear for one, a group and all. The cards follow the appearance (white in light, dark gray in dark, with every control and text of the library on them); the black and the bar do not. Controls first is proposed: they keep their place under the status items whatever the notices do, and the notices scroll in their own card.",
  "Switches for the owner: Motion (none, the rule, or the edge sliding in 0.22 s, drawn by the renderer; the windows do not move during it either). Width (320, 360, 400). The cropped edge's corners (as the other corners, larger, square). The dock (stays and is clipped if it reaches, or centers in what remains). Banners (A inside the area, top end; or on the black, a bay that grows down from the bar at its end). Screen corners (rounded or square).",
  "Hover: as in T203, a banner's and a row's close control shows under the pointer and while the keyboard is in it, and a banner waits while the pointer is over it.",
];

//
// Props.
//

interface SceneProps {
  readonly screenW: number;
  readonly screenH: number;
  readonly hasCorners: boolean;
  readonly width: number;
  readonly isOpen: boolean;
  /** Files alone (a narrow screen, where Messages would reach past the screen's edge). */
  readonly isFilesAlone: boolean;
  readonly edge: Edge;
  readonly motion: Motion;
  readonly isDockRecentered: boolean;
  readonly isControlsFirst: boolean;
  readonly bannerPlace: BannerPlace;
  readonly banners: ReactNode;
  readonly notices: readonly Notice[];
  readonly openSources: readonly NoticeSource[];
  readonly isDoNotDisturb: boolean;
  readonly clockRef?: RefObject<HostNode | null>;
  readonly panelRef?: RefObject<HostNode | null>;
  readonly testID: string;
  readonly onToggle: () => void;
  readonly onClose: () => void;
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
  readonly hasCorners?: boolean;
  readonly width?: number;
  readonly isOpen: boolean;
  readonly isControlsFirst?: boolean;
  readonly bannerPlace?: BannerPlace;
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

const ScreenBox = tiwi.view`
  relative
  overflow-hidden
`;

const ScreenContent = tiwi.view`
  relative
`;

// A banner in the area, at its top end (T203's A).
const AreaBanners = tiwi(Column)`
  absolute
  top-[36px]
  end-2
  gap-2
`;

// The bay: a black notch that grows down from the bar at its end and holds the banners on black.
const Bay = tiwi(Column)`
  absolute
  top-[28px]
  end-0
  gap-2
  ps-3
  pe-2
  pt-2
  pb-3
  bg-black
  rounded-bl-[16px]
  corner-continuous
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
    screenW, screenH, hasCorners, width, isOpen, isFilesAlone, edge, motion, isDockRecentered, isControlsFirst, bannerPlace, banners,
    notices, openSources, isDoNotDisturb, clockRef, panelRef, testID,
    onToggle, onClose, onOpenNotice, onClear, onClearGroup, onClearAll, onToggleGroup, onDoNotDisturb, onAction,
  } = props;
  const frame = barFrame(CORNER, "black", bar(screenW))!;
  const r = cornerRadius(CORNER);
  const edgeRadius = edge === "same" ? r : edge === "larger" ? 2 * r : 0;
  const panel = (
    <NotificationCenter
      design="column"
      isControlsFirst={isControlsFirst}
      notices={notices}
      openSources={openSources}
      isDoNotDisturb={isDoNotDisturb}
      close="hover"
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
        clock={{ isOpen, isDoNotDisturb, focusRef: clockRef, onPress: onToggle }}
        crop={{
          width: isOpen ? width : 0,
          screenWidth: screenW,
          screenHeight: screenH,
          edgeRadius,
          spring: motion === "slide" ? SLIDE : undefined,
          isDockRecentered,
          panel: isOpen ? panel : null,
          onDesktopPress: onClose,
        }}
        testID={testID}
      />
      {isOpen || !banners ? null : bannerPlace === "area" ? (
        <AreaBanners role="group" aria-label={strings.notifications.banners}>{banners}</AreaBanners>
      ) : (
        <Bay role="group" aria-label={strings.notifications.banners}>{banners}</Bay>
      )}
    </ScreenContent>
  );

  return (
    <ScreenBox role="none" style={{ w: screenW, h: screenH }}>
      <ScreenMask corner={hasCorners ? CORNER : "square"} w={screenW} h={screenH}>{desktop}</ScreenMask>
    </ScreenBox>
  );
};

const Compare: FC = () => {
  const [isOpen, setIsOpen] = useState(true);
  const [motion, setMotion] = useState<Motion>("none");
  const [width, setWidth] = useState("360");
  const [edge, setEdge] = useState<Edge>("same");
  const [order, setOrder] = useState("controls");
  const [dock, setDock] = useState("stays");
  const [bannerPlace, setBannerPlace] = useState<BannerPlace>("area");
  const [corners, setCorners] = useState("on");
  const [notices, setNotices] = useState<Notice[]>(() => [...IN_CENTER]);
  const [openSources, setOpenSources] = useState<NoticeSource[]>([]);
  const [isDoNotDisturb, setIsDoNotDisturb] = useState(false);
  const [banners, setBanners] = useState<Banner[]>([]);
  const [feedback, setFeedback] = useState("");
  const [shouldFocusPanel, setShouldFocusPanel] = useState(false);
  const count = useRef(0);
  const clockRef = useRef<HostNode | null>(null);
  const panelRef = useRef<HostNode | null>(null);
  const bannerRefs = useRef(new Map<string, RefObject<HostNode | null>>());
  const refFor = (key: string) => {
    let ref = bannerRefs.current.get(key);
    if (!ref) { ref = { current: null }; bannerRefs.current.set(key, ref); }
    return ref;
  };

  // The panel takes the focus when it opens; it goes back to the clock when it closes from inside.
  useEffect(() => {
    if (isOpen && shouldFocusPanel && panelRef.current) { native.focus(panelRef.current); setShouldFocusPanel(false); }
  }, [isOpen, shouldFocusPanel]);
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
          <ControlLabel>Motion</ControlLabel>
          <SegmentedControl label="Motion" options={MOTIONS} value={motion} size="small" testID="nb-motion" onChange={setMotion} />
          <ControlLabel>Width</ControlLabel>
          <SegmentedControl label="Width" options={WIDTHS} value={width} size="small" testID="nb-width" onChange={setWidth} />
          <ControlLabel>Edge</ControlLabel>
          <SegmentedControl label="Cropped edge's corners" options={EDGES} value={edge} size="small" testID="nb-edge" onChange={setEdge} />
        </Control>
        <Control>
          <ControlLabel>Order</ControlLabel>
          <SegmentedControl label="Order" options={ORDERS} value={order} size="small" testID="nb-order" onChange={setOrder} />
          <ControlLabel>Dock</ControlLabel>
          <SegmentedControl label="Dock" options={DOCKS} value={dock} size="small" testID="nb-dock" onChange={setDock} />
          <ControlLabel>Corners</ControlLabel>
          <SegmentedControl label="Screen corners" options={CORNERS} value={corners} size="small" testID="nb-corners" onChange={setCorners} />
        </Control>
        <Control>
          <ControlLabel>Banners</ControlLabel>
          <SegmentedControl label="Banners" options={BANNERS} value={bannerPlace} size="small" testID="nb-banners" onChange={setBannerPlace} />
          <ControlLabel>Post</ControlLabel>
          {POSTS.map(p => <Button key={p.kind} size="small" testID={`nb-post-${p.kind}`} onPress={() => post(p.kind)}>{p.label}</Button>)}
          <Button size="small" variant="light" testID="nb-key" onPress={desktopKey}>Super+N</Button>
        </Control>
        <Feedback testID="nb-feedback">{feedback || "The clock opens and closes the panel; Escape inside it or a press on the desktop's background closes it."}</Feedback>
        <Scene
          screenW={1440}
          screenH={900}
          hasCorners={corners === "on"}
          width={Number(width)}
          isOpen={isOpen}
          isFilesAlone={false}
          edge={edge}
          motion={motion}
          isDockRecentered={dock === "centers"}
          isControlsFirst={order === "controls"}
          bannerPlace={bannerPlace}
          banners={banners.length ? banners.map(b => (
            <NotificationBanner
              key={b.key}
              bannerKey={b.key}
              notice={b.notice}
              close="hover"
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
          testID="nb"
          onToggle={toggle}
          onClose={() => close(false)}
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
    caption, screenW = 1440, screenH = 900, hasCorners = true, width = 360, isOpen, isControlsFirst = true, bannerPlace = "area",
    banners = [], notices = IN_CENTER, openSources = [], isDoNotDisturb = false,
  } = props;
  return (
    <CaseBox>
      <Caption>{caption}</Caption>
      <Scene
        screenW={screenW}
        screenH={screenH}
        hasCorners={hasCorners}
        width={width}
        isOpen={isOpen}
        isFilesAlone={screenW < 1440}
        edge="same"
        motion="none"
        isDockRecentered={false}
        isControlsFirst={isControlsFirst}
        bannerPlace={bannerPlace}
        banners={banners.length ? banners.map(n => (
          <NotificationBanner key={n.id} bannerKey={`case-${n.id}`} notice={n} close="hover" time={600000} focusRef={{ current: null }} onExpire={noop} onOpen={noop} onClose={noop} onAction={noop} />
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

export const OnBlackCompare = entry("Desktop: notifications and controls on black (compare)", () => <Compare />,
  { ...OPTIONS, size: [1904, 1064] });

export const OnBlackClosed = entry("Desktop: notifications and controls on black, closed, a banner in the area (compare)", () => (
  <Case caption="Closed: the full rounded area, one banner at its top end (A)." isOpen={false} banners={[NOTICES.message]} />
), OPTIONS);

export const OnBlackFew = entry("Desktop: notifications and controls on black, open with a few (compare)", () => (
  <Case caption="Open, 360 pt, controls first: the area cropped from its end; Messages, partly under the crop, is clipped where it was." isOpen />
), OPTIONS);

export const OnBlackMany = entry("Desktop: notifications and controls on black, open with many (compare)", () => (
  <Case caption="Many notices: the controls keep their place; the notices scroll in their own card." isOpen notices={MANY} openSources={["messages", "calendar", "files"]} />
), OPTIONS);

export const OnBlackQuiet = entry("Desktop: notifications and controls on black, notifications first, Do Not Disturb (compare)", () => (
  <Case caption="Notifications first, Do Not Disturb on: the notices' card on top, the controls under it." isOpen isControlsFirst={false} isDoNotDisturb />
), OPTIONS);

export const OnBlackNarrow = entry("Desktop: notifications and controls on black, a 1280 by 800 screen (compare)", () => (
  <Case caption="A 1280 by 800 screen with a 400 pt panel, nearly a third of the width: the area keeps 880 pt; Files alone, its end under the crop." screenW={1280} screenH={800} width={400} isOpen />
), { ...OPTIONS, size: [1328, 880] });

export const OnBlackSquare = entry("Desktop: notifications and controls on black, square screen corners (compare)", () => (
  <Case caption="Square screen corners: the black bar and the rounded area as before, the screen itself not rounded." hasCorners={false} isOpen />
), OPTIONS);

export const OnBlackBay = entry("Desktop: notifications and controls on black, banners in a bay (compare)", () => (
  <Case caption="Banners on black: a bay that grows down from the bar at its end and holds them, the area's top end giving way to it." isOpen={false} bannerPlace="bay" banners={[NOTICES.message, NOTICES.event]} />
), OPTIONS);
