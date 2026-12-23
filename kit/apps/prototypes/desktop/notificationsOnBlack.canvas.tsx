// Notifications and controls on black (T225), the direction the owner chose on 2026-12-21 (T203:
// banners at the top end under the status items; the clock opens this column): on the desktop
// with the black menu bar and the rounded area under it (T133), the controls and the
// notifications sit straight on the black at the screen's end, shown by cropping the rounded area
// from its end edge. The wallpaper, the windows and the dock do not move: the area's edge moves
// in and clips them. The first entry is live, with a switch for each choice still the owner's;
// the others hold the cases. The research and the reasons: kit/design/notifications.md,
// sections 11 and 13. Every notice is made up.
import { useEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { native, type HostNode } from "@rouge-kit/react";
import { Button, Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { CROP_MOTION, Desktop, type DesktopCropMotion } from "./desktop.tsx";
import { NotificationBanner } from "./notificationBanner.tsx";
import type { LevelBarLook } from "./levelBar.tsx";
import type { NotificationCardControls, NotificationCardFade } from "./notificationCard.tsx";
import { NotificationCenter, type NotificationNoticeLook } from "./notificationCenter.tsx";
import { QuickControls, type QuickControlsLayout } from "./quickControls.tsx";
import { IN_CENTER, MANY, NOTICES, SOURCES, type Notice, type NoticeKind, type NoticeSource } from "./notifications.ts";
import { barFrame, cornerRadius, type BarMetrics, type CornerChoice } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { strings } from "./strings.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Motion = "none" | "slide" | "standard";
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


/** The column's width, fixed: a 360 pt notice, as wide as a banner, and 16 pt each side (the
 *  owner, 2026-12-21: "we won't allow resizing this panel"). */
const WIDTH = 392;

const EDGES: { value: Edge; label: string }[] = [
  { value: "same", label: "As the other corners" },
  { value: "larger", label: "Larger" },
  { value: "square", label: "Square" },
];

const MOTIONS: { value: Motion; label: string }[] = [
  { value: "none", label: "None" },
  { value: "slide", label: "Slide and reveal (proposed)" },
  { value: "standard", label: "The standard motion" },
];

/** The column on the standard motion (D229, T291's kit/docs/motion.md, not on main yet): the edge
 *  on Move (0.4 s in, 0.3 s back), the content's zoom and fade on Appear (0.25 s in, 0.2 s out),
 *  no bounce; the zoom's start and the fade's delay are the sliders'. The same values as T291's
 *  own knob on this entry, so that both show one standard; when it lands, its classes replace
 *  these numbers. */
const STANDARD = { edge: [0.4, 0], edgeOut: [0.3, 0], reveal: [0.25, 0], revealOut: [0.2, 0] } satisfies Partial<DesktopCropMotion>;


const QUICK: { value: QuickControlsLayout; label: string }[] = [
  { value: "pairs", label: "A. Wide tiles (proposed)" },
  { value: "round", label: "B. Round toggles" },
  { value: "sizes", label: "C. Two sizes" },
];

const FADES: { value: NotificationCardFade; label: string }[] = [
  { value: "edge", label: "Edge fade (proposed)" },
  { value: "ramp", label: "Color ramp (before)" },
];

const SLIDERS: { value: LevelBarLook; label: string }[] = [
  { value: "overlay", label: "Inverted overlay (proposed)" },
  { value: "bar", label: "Filled bar" },
];

const CLOCKS: { value: string; label: string }[] = [
  { value: "time", label: "Time only (proposed)" },
  { value: "icon", label: "With the Control Center's icon" },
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
  "Decided by the owner (2026-12-21, T203 and T225): banners at the top end, under the status items; the clock opens this column on the black (the owner, 2026-12-23: \"Let's try with just the time at the top, without the control center icon.\"; the Clock switch shows the icon again). Opening it crops the rounded area from its end edge: the edge, with its two corners, moves in by the column's width; the wallpaper, the windows and the dock stay exactly where they are and are clipped. That button opens and closes it, and so does Super+N (the button stands in for the key). Escape, or a press anywhere on the desktop (the wallpaper, a window, the dock), closes it, and that press goes to nothing under it: the owner's \"Escape and click anywhere on desktop closes: yes (doesn't give the click to an app)\".",
  "The column (the owner, 2026-12-21, round three): the bar's own black in both appearances, always in the dark treatment; the sections straight on it with no box (the Control Center, the Notifications heading), each notice in a box of its own (\"The notifications themselves should have their background and box around\"). Each notice with its app's tile, laid out exactly as a banner, 360 pt wide, only the material differing (\"The goal is that the notification layout is 100% the same in notification center and when showed standalone. Which is why we won't allow resizing this panel.\"): so the column is fixed at 392 pt, 16 pt each side. A notice not yet seen has an accent dot before its time. The whole column is one scroll, its height, the controls with the notices, its ends fading and bouncing even when everything fits (\"The scroll area is going to be the full height of the black side panel\").",
  "Controls under the pointer (the owner: \"The controls on hover shouldn't change the layout. Let's have them be on the right, and have them fade the last line of text to their left.\", then \"the overlay buttons alignments/margins are bad\"): a notice's close control and its actions show only while the pointer is over it or the keyboard is in it, and nothing moves. Then (2026-12-22): \"The button placement doesn't work. Maybe fade two lines like macOS does?\", and (2026-12-23): \"Buttons on hover should be placed relative to the notifications border. Right now they float randomly.\" So they sit in the box's corners, 10 pt from its border on both sides whatever the text: the close control in the top end corner, where the time and the unread dot give way to it whole; the actions in the bottom end corner, over the text's last lines, which fade out under the system's edge fade (24 pt) to their left. Buttons, never a menu: one press does the action. Up to three; at this width three short labels fit, and past that they cover more of the lines.",
  "The notice's text (2026-12-22: \"The various texts need more space in between them. Is it just one font size?\"): three steps, proposed: the app's name and the time 11 pt over 14 (the name medium), 4 pt, the title 13 pt semibold, 2 pt, the body 13 pt, lines of 17; 12 pt between the app's tile and the text. The Notification Settings button is a regular button (\"The notification settings button should be a regular size button.\").",
  "The standard motion (D229, T291), to compare (the owner, 2026-12-23: \"let's also try our standard springs that were shipped (or are in the process of shipping) in addition to the current animation.\"): the Motion switch's third choice puts the edge on Move, 0.4 s in and 0.3 s back, and the content's zoom and blur fade on Appear, 0.25 s in and 0.2 s out (the fade leaves on 0.25 s: an element has one spring for its entrance and exit), no bounce; the zoom and the delay as the sliders say, the duration slider being the proposed slide's only. The proposed slide stays the default.",
  "Groups (the owner, 2026-12-23: \"I don't understand the categories headers for notifications. One says \"Notifications\", the other \"messages\"?\"): the column has one heading, Notifications, with Clear All. An app's notices have no header of their own, since each one names its app: a group shows its newest notice, 6 pt from the others in it against 12 pt between groups, and under it a button, \"2 more from Messages\", that shows the rest (Show Less folds them again). Clearing a group is clearing its notices one by one, or Clear All.",
  "The motion (proposed values; the curve is provisional until the system's standard curves, T291). The owner: \"The animation is good, and the blur fade works. We can even try 0.25s IMO.\" The edge moves on a critically damped spring of 0.25 s, easing into rest with no visible stop. The column's content zooms from 96% on the same spring and comes in with the system's blur fade of 0.25 s, 40 ms behind the edge (the owner, 2026-12-23: \"Let's move the delay to 40ms.\"); closing, it blurs out while the edge returns. The sliders set the edge's duration, the zoom's start and the fade's delay; None makes everything land at once.",
  "Still the owner's: controls or notifications first, the cropped edge's corners, the dock (stays and is clipped, or centers in what remains), banners inside the area at its top end (proposed, the decided place) or in a black bay from the bar, and the screen's corners.",
  "The Control Center (T203; T193's option 2, layout A chosen there): tiles that toggle in one press, after Android's quick settings. A tile's chevron, and the round button beside the volume, open the setting's menu under it, the same menu as its item in the bar (the owner: \"For the Wifi/Bluetooth/etc menus, we'll just use the same dropdowns/popovers that we'll use for the status icons. This way we don't introduce different UI.\"). One way in (\"Let's have a combined center + clock button\"): the clock is that button, and the column takes the focus at its top, the first tile; with notifications first, on the notifications. The brightness and volume bars are the system overlay turned over (\"The inverted overlays work.\"); the Sliders switch keeps the filled bar for comparison. The tiles alone and their menus: \"Desktop: Control Center (compare)\" and the two entries after it.",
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
  readonly motion: DesktopCropMotion | undefined;
  readonly isDockRecentered: boolean;
  readonly isControlsFirst: boolean;
  readonly bannerPlace: BannerPlace;
  readonly noticeLook: NotificationNoticeLook;
  readonly controls: NotificationCardControls;
  readonly fade: NotificationCardFade;
  /** The Control Center's icon before the time on the clock's button. */
  readonly hasClockIcon: boolean;
  readonly quickLayout: QuickControlsLayout;
  readonly sliderLook: LevelBarLook;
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
  readonly hasCorners?: boolean;
  readonly width?: number;
  readonly isOpen: boolean;
  readonly isControlsFirst?: boolean;
  readonly bannerPlace?: BannerPlace;
  readonly noticeLook?: NotificationNoticeLook;
  /** "shown": the controls drawn as under the pointer, for a still picture. */
  readonly controls?: NotificationCardControls;
  readonly fade?: NotificationCardFade;
  readonly quickLayout?: QuickControlsLayout;
  readonly sliderLook?: LevelBarLook;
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

const SliderBox = tiwi.view`
  w-[140px]
`;

const Value = tiwi.text`
  w-14
  text-xs
  text-secondary
  tabular-nums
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
    screenW, screenH, hasCorners, width, isOpen, isFilesAlone, edge, motion, isDockRecentered, isControlsFirst, bannerPlace, noticeLook, controls, fade, hasClockIcon, quickLayout, sliderLook, banners,
    notices, openSources, isDoNotDisturb, clockRef, panelRef, tilesRef, testID,
    onToggle, onClose, onReveal, onOpenNotice, onClear, onClearGroup, onClearAll, onToggleGroup, onDoNotDisturb, onAction,
  } = props;
  // The bar's first and last ink 16 pt from the screen's ends, as the menu bar settled it (T430),
  // not moved in to clear the screen's corner as the black bar of T133 does.
  const frame = { ...barFrame(CORNER, "black", bar(screenW))!, ps: 16, pe: 16 };
  const r = cornerRadius(CORNER);
  const edgeRadius = edge === "same" ? r : edge === "larger" ? 2 * r : 0;
  const panel = (
    <NotificationCenter
      design="column"
      isControlsFirst={isControlsFirst}
      notices={notices}
      openSources={openSources}
      isDoNotDisturb={isDoNotDisturb}
      noticeControls={controls}
      noticeFade={fade}
      noticeLook={noticeLook}
      quickControls={<QuickControls layout={quickLayout} sliderLook={sliderLook} isDoNotDisturb={isDoNotDisturb} tilesRef={tilesRef} testID={`${testID}-cc`} onDoNotDisturb={onDoNotDisturb} />}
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
        clock={{ isOpen, isDoNotDisturb, hasControls: true, hasControlsIcon: hasClockIcon, focusRef: clockRef, onPress: onToggle }}
        crop={{
          width,
          isOpen,
          screenWidth: screenW,
          screenHeight: screenH,
          edgeRadius,
          motion,
          isDockRecentered,
          panel,
          onReveal,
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
  const [motion, setMotion] = useState<Motion>("slide");
  const [fade, setFade] = useState<NotificationCardFade>("edge");
  const [clockLook, setClockLook] = useState("time");
  const [duration, setDuration] = useState(CROP_MOTION.edge[0]);
  const [zoomFrom, setZoomFrom] = useState(CROP_MOTION.zoomFrom);
  const [revealDelay, setRevealDelay] = useState(CROP_MOTION.revealDelay);
  const [edge, setEdge] = useState<Edge>("same");
  const [order, setOrder] = useState("controls");
  const [quickLayout, setQuickLayout] = useState<QuickControlsLayout>("pairs");
  const [sliderLook, setSliderLook] = useState<LevelBarLook>("overlay");
  const [dock, setDock] = useState("stays");
  const [bannerPlace, setBannerPlace] = useState<BannerPlace>("area");
  const [corners, setCorners] = useState("on");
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

  // The column takes the focus when it opens, at its top: the first tile when the controls come
  // first, the column itself (its notices) when they come first. It goes back to the combined
  // clock button when it closes from inside. The content is there once it has come in.
  useEffect(() => {
    const target = order === "controls" ? tilesRef.current : panelRef.current;
    if (isOpen && shouldFocusPanel && target) { native.focus(target); setShouldFocusPanel(false); }
  }, [isOpen, shouldFocusPanel, order, revealed]);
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
          <ControlLabel>Edge</ControlLabel>
          <SegmentedControl label="Cropped edge's corners" options={EDGES} value={edge} size="small" testID="nb-edge" onChange={setEdge} />
        </Control>
        <Control>
          <ControlLabel>Duration</ControlLabel>
          <SliderBox role="none">
            <Slider label="Duration" value={duration} min={0.2} max={1} step={0.05} size="small" testID="nb-duration" onChange={setDuration} />
          </SliderBox>
          <Value>{`${duration.toFixed(2)} s`}</Value>
          <ControlLabel>Zoom from</ControlLabel>
          <SliderBox role="none">
            <Slider label="Zoom from" value={zoomFrom} min={0.9} max={1} step={0.01} size="small" testID="nb-zoom" onChange={setZoomFrom} />
          </SliderBox>
          <Value>{`${Math.round(zoomFrom * 100)}%`}</Value>
          <ControlLabel>Delay</ControlLabel>
          <SliderBox role="none">
            <Slider label="Fade delay" value={revealDelay} min={0} max={200} step={10} size="small" testID="nb-delay" onChange={setRevealDelay} />
          </SliderBox>
          <Value>{`${revealDelay} ms`}</Value>
        </Control>
        <Control>
          <ControlLabel>Controls</ControlLabel>
          <SegmentedControl label="Control Center layout" options={QUICK} value={quickLayout} size="small" testID="nb-quick" onChange={setQuickLayout} />
          <ControlLabel>Sliders</ControlLabel>
          <SegmentedControl label="Sliders" options={SLIDERS} value={sliderLook} size="small" testID="nb-sliders" onChange={setSliderLook} />
          <ControlLabel>Fade</ControlLabel>
          <SegmentedControl label="Text under the controls" options={FADES} value={fade} size="small" testID="nb-fade" onChange={setFade} />
        </Control>
        <Control>
          <ControlLabel>Clock</ControlLabel>
          <SegmentedControl label="Clock" options={CLOCKS} value={clockLook} size="small" testID="nb-clock" onChange={setClockLook} />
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
        <Feedback testID="nb-feedback">{feedback || "The clock opens the column; Escape, or a press anywhere on the desktop, closes it."}</Feedback>
        <Scene
          screenW={1440}
          screenH={900}
          hasCorners={corners === "on"}
          width={WIDTH}
          isOpen={isOpen}
          isFilesAlone={false}
          edge={edge}
          motion={motion === "slide" ? { edge: [duration, CROP_MOTION.edge[1]], zoomFrom, revealDelay } : motion === "standard" ? { ...STANDARD, zoomFrom, revealDelay } : undefined}
          isDockRecentered={dock === "centers"}
          isControlsFirst={order === "controls"}
          bannerPlace={bannerPlace}
          noticeLook="tiles"
          controls="hover"
          fade={fade}
          hasClockIcon={clockLook === "icon"}
          quickLayout={quickLayout}
          sliderLook={sliderLook}
          banners={banners.length ? banners.map(b => (
            <NotificationBanner
              key={b.key}
              bannerKey={b.key}
              notice={b.notice}
              controls="hover"
              fade={fade}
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
    caption, screenW = 1440, screenH = 900, hasCorners = true, width = WIDTH, isOpen, isControlsFirst = true, bannerPlace = "area",
    noticeLook = "tiles", controls = "hover", fade = "edge", quickLayout = "pairs", sliderLook = "overlay", banners = [], notices = IN_CENTER, openSources = [], isDoNotDisturb = false,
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
        motion={undefined}
        isDockRecentered={false}
        isControlsFirst={isControlsFirst}
        bannerPlace={bannerPlace}
        noticeLook={noticeLook}
        controls={controls}
        fade={fade}
        hasClockIcon={false}
        quickLayout={quickLayout}
        sliderLook={sliderLook}
        banners={banners.length ? banners.map(n => (
          <NotificationBanner key={n.id} bannerKey={`case-${n.id}`} notice={n} controls={controls} fade={fade} time={600000} focusRef={{ current: null }} onExpire={noop} onOpen={noop} onClose={noop} onAction={noop} />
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
  { ...OPTIONS, size: [1904, 1120] });

export const OnBlackClosed = entry("Desktop: notifications and controls on black, closed, a banner in the area (compare)", () => (
  <Case caption="Closed: the full rounded area, one banner at its top end (A)." isOpen={false} banners={[NOTICES.message]} />
), OPTIONS);

export const OnBlackFew = entry("Desktop: notifications and controls on black, open with a few (compare)", () => (
  <Case caption="Open, 360 pt, controls first, straight on the black: the area cropped from its end; Messages, partly under the crop, is clipped where it was. The Control Center's wide tiles (A) on top; each app's notices under its name; a dot for the two not yet seen." isOpen />
), OPTIONS);

export const OnBlackControlsShown = entry("Desktop: notifications and controls on black, controls shown (compare)", () => (
  <Case caption="The controls as the pointer or the keyboard shows them, on every notice at once for this picture: the close control and the actions as buttons, one press each; and on a banner in the area." isOpen={false} controls="shown" banners={[NOTICES.message]} />
), OPTIONS);

export const OnBlackControlsShownOpen = entry("Desktop: notifications and controls on black, open, controls shown (compare)", () => (
  <Case caption="Open, the controls of every notice shown as under the pointer, for this picture." isOpen controls="shown" />
), OPTIONS);

export const OnBlackMany = entry("Desktop: notifications and controls on black, open with many (compare)", () => (
  <Case caption="Many notices: the column scrolls as one, the controls with the notices, its ends fading." isOpen notices={MANY} openSources={["messages", "calendar", "files"]} />
), OPTIONS);

export const OnBlackQuiet = entry("Desktop: notifications and controls on black, notifications first, Do Not Disturb (compare)", () => (
  <Case caption="Notifications first, Do Not Disturb on: the notices on top, the controls under them." isOpen isControlsFirst={false} isDoNotDisturb />
), OPTIONS);

export const OnBlackNarrow = entry("Desktop: notifications and controls on black, a 1280 by 800 screen (compare)", () => (
  <Case caption="A 1280 by 800 screen: the 392 pt column, nearly a third of the width, leaves the area 888 pt; Files alone, its end under the crop." screenW={1280} screenH={800} isOpen />
), { ...OPTIONS, size: [1328, 880] });

export const OnBlackSquare = entry("Desktop: notifications and controls on black, square screen corners (compare)", () => (
  <Case caption="Square screen corners: the black bar and the rounded area as before, the screen itself not rounded." hasCorners={false} isOpen />
), OPTIONS);

export const OnBlackBay = entry("Desktop: notifications and controls on black, banners in a bay (compare)", () => (
  <Case caption="Banners on black: a bay that grows down from the bar at its end and holds them, the area's top end giving way to it." isOpen={false} bannerPlace="bay" banners={[NOTICES.message, NOTICES.event]} />
), OPTIONS);
