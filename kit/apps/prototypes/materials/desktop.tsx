// The desktop example of the Materials group (T115): two windows over a wallpaper with detail,
// under a menu bar and over a dock. The windows move by their title bars, over the wallpaper and
// over each other, and the one pressed comes to the front, as a window manager would do it; here
// the example does it itself. Each window's background outside its content (the title bar, the
// toolbar, the sidebar, the frame around the content) is a translucent material over a blur of
// what is behind the window; the content stays opaque. The material is one of T061's candidates,
// chosen with the control in the menu bar (A by default, as macOS's menu material measured), or
// one of T127's less gray ones (D to G). A palette at the top end switches how selected rows are
// drawn in the windows' lists, tables and sidebars (looks.tsx; Today by default).
//
// A drag places the window at its place at the press plus the pointer's travel since the press
// (`TrackEvent.dx`, `dy`, window points), never from where the window was last drawn, so a frame
// that is late to show the last move does not throw the next one off.
//
// The windows also declare that they follow the drag of their title bars (`follow`, the
// default; docs/drags.md): the interface thread draws each one where this code will put it, in
// the frame of each move, and this code still places it. The "Dragging" switch (corners.tsx)
// turns that off, and the windows move only when this code's commit comes back, a trip later.
import { useRef, useState, type ReactNode } from "react";
import type { TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl, WindowChromeContext } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import { CANDIDATES, MORE, POPUP, Poster, material } from "./material.tsx";
import { Looks, LookSwitches, useLooks } from "./looks.tsx";
import type { BarFrame } from "../desktop/screen-corners.tsx";

export const DESKTOP_W = 1200, DESKTOP_H = 760;
export const MENU_H = 28;
const LOOKS_W = 268;

type WindowId = "files" | "messages";
type Place = [number, number];
const START: Record<WindowId, Place> = { files: [60, 70], messages: [440, 250] };

/** Where the menu bar sits, how far its items stand from its ends and how it looks (T133,
 *  desktop/screen-corners.tsx: a screen with rounded corners); without it, across the top, 28 pt,
 *  items 16 pt from the ends. */
export type { BarFrame };
/** The windows' first places and sizes, for the screen corners' cases (corners.tsx). */
export type WindowPlaces = Partial<Record<WindowId, { at: Place; w?: number; h?: number }>>;

/** The chrome's material, by the control's value: T061's candidates and T127's (material.tsx). */
export type ChromeChoice = "today" | "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h";
const CHOICES: { value: ChromeChoice; label: string }[] = [
  { value: "today", label: "Today" }, { value: "a", label: "A" }, { value: "b", label: "B" }, { value: "c", label: "C" },
  { value: "d", label: "D" }, { value: "e", label: "E" }, { value: "f", label: "F" }, { value: "g", label: "G" }, { value: "h", label: "H" },
];
export const CHROME_MATERIALS = [...CANDIDATES, ...MORE];
export function chromeMaterial(choice: ChromeChoice) {
  const c = CHROME_MATERIALS[CHOICES.findIndex((x) => x.value === choice)]!;
  return material(c.base, c.opacity, c.radius, c.saturation);
}

// The menu bar with a frame (BarFrame): its padding from the frame; floating, a hairline all round
// (line-2, as a window's edge: line-1 hardly shows over the material); black, a band with the
// dark appearance's inks (white at 90% and 58%) and no hairline.
// (Written out where used: a class lookup cannot be read at build time.)
// With the black bar, the wallpaper and the windows in an area of their own under it, its corners
// rounded (the radius in style).
const AREA = "overflow-hidden corner-continuous";

const DockTile = tiwi.view`flex items-center justify-center size-12 rounded-xl corner-continuous ${{ hue: { blue: "bg-[#3b82c4]", green: "bg-[#3faa5a]", orange: "bg-orange-400", violet: "bg-violet-500" } }}`;

/** The desktop's switches: the window material, the selection looks, and whether the windows
 *  follow the pointer on the interface thread (T135; true by default). */
export function useDesktopSwitches(initialChrome: ChromeChoice = "a") {
  const [chrome, setChrome] = useState<ChromeChoice>(initialChrome);
  const looks = useLooks();
  const [follow, setFollow] = useState(true);
  return { chrome, setChrome, looks, follow, setFollow };
}
export type DesktopSwitches = ReturnType<typeof useDesktopSwitches>;

/** The desktop; `bar` is the menu bar's and the dock's paint (the entry's knobs). `answerMs`,
 *  for the behaviour test only: each move of a drag holds the app's thread that long before it
 *  answers, as a busy app would, so the test sees the window still land where the pointer is.
 *  `plainChrome`, for the drag bench only: the windows' opaque chrome tone, as a baseline.
 *  `switches`: the material's, the selection's and the dragging's state, held by the caller, so
 *  that a desktop drawn again from scratch (a new case of the screen corners, corners.tsx) keeps
 *  them. `follow`, without `switches`: the windows follow the pointer (docs/drags.md);
 *  `followLimits` false, for the behaviour test only, leaves out the declared limit below the
 *  menu bar, which this code still keeps, so the test sees the app's placement win. */
export function MaterialsDesktop({ bar = material(POPUP, 0.8, 30, 1), initialChrome = "a", answerMs = 0, plainChrome = false, barFrame, windows, switches, follow = true, followLimits = true }: { bar?: Record<string, unknown>; initialChrome?: ChromeChoice; answerMs?: number; plainChrome?: boolean; barFrame?: BarFrame; windows?: WindowPlaces; switches?: DesktopSwitches; follow?: boolean; followLimits?: boolean }) {
  const start: Record<WindowId, Place> = { files: windows?.files?.at ?? START.files, messages: windows?.messages?.at ?? START.messages };
  const [places, setPlaces] = useState(start);
  // The places as last set, which a press reads before any render shows them.
  const latest = useRef(start);
  const barBottom = barFrame ? barFrame.y + barFrame.h : MENU_H;
  const black = barFrame?.look === "black";
  // The black bar's area: what is under the bar, clipped to the area's rounded corners, in the
  // desktop's own coordinates.
  const inArea = (node: ReactNode) => !black ? node : (
    <view testID="mat-area" className={AREA} style={{ abs: [0, barBottom], w: DESKTOP_W, h: DESKTOP_H - barBottom, radius: barFrame!.area }}>
      <view style={{ abs: [0, -barBottom], w: DESKTOP_W, h: DESKTOP_H }}>{node}</view>
    </view>
  );
  // Back to front: the last is in front, and has the focus.
  const [order, setOrder] = useState<WindowId[]>(["files", "messages"]);
  // The press being followed: read by the next event at once, before any render.
  const grab = useRef<{ id: WindowId; from: Place } | null>(null);
  const own = useDesktopSwitches(initialChrome);
  const { chrome, setChrome, looks } = switches ?? own;
  // Whether the windows follow the pointer: the switches' when the caller holds them, else `follow`.
  const following = switches ? switches.follow : follow;
  // `plainChrome`, for the drag bench only: the frames' own opaque chrome, no material.
  const paint = plainChrome ? undefined : chromeMaterial(chrome);

  const track = (id: WindowId) => (e: TrackEvent) => {
    if (e.phase === "down") {
      grab.current = { id, from: latest.current[id] };
      setOrder((o) => [...o.filter((w) => w !== id), id]);
      return;
    }
    const g = grab.current;
    if (!g || g.id !== id) return;
    if (answerMs > 0) { const end = Date.now() + answerMs; while (Date.now() < end) { /* busy */ } }
    // The title bar stays below the menu bar, as a window manager keeps it.
    const to: Place = e.canceled ? g.from : [g.from[0] + e.dx, Math.max(barBottom, g.from[1] + e.dy)];
    latest.current = { ...latest.current, [id]: to };
    setPlaces(latest.current);
    if (e.phase === "up") grab.current = null;
  };

  const front = order[order.length - 1];
  const win = (id: WindowId) => (
    <view key={id} testID={`mat-desk-${id}-place`} style={{ abs: places[id] }}
      follow={following ? { axes: "both", within: followLimits ? { y: [barBottom, null] } : undefined } : undefined}>
      <WindowChromeContext.Provider value={{ material: paint, onBarTrack: track(id) }}>
        {id === "files"
          ? <Files width={windows?.files?.w ?? 760} height={windows?.files?.h ?? 460} isActive={front === "files"} testID="mat-desk-files" />
          : <Messages start={4} width={windows?.messages?.w ?? 700} height={windows?.messages?.h ?? 480} isActive={front === "messages"} testID="mat-desk-messages" />}
      </WindowChromeContext.Provider>
    </view>
  );

  return (
    <view className="relative overflow-hidden" style={{ w: DESKTOP_W, h: DESKTOP_H }}>
      {inArea(<>
        <Poster w={DESKTOP_W} h={DESKTOP_H} seed={8} label="" />
        <Looks looks={looks}>{order.map(win)}</Looks>
      </>)}
      <view testID="mat-menubar" className={!barFrame ? "flex flex-row items-center gap-4 px-4 border-b-hairline border-line-1"
        : barFrame.look === "strip" ? "flex flex-row items-center gap-4 border-hairline border-line-2 corner-continuous"
        : barFrame.look === "black" ? "flex flex-row items-center gap-4 bg-black" : "flex flex-row items-center gap-4 border-b-hairline border-line-1"}
        style={barFrame ? { abs: [barFrame.x, barFrame.y], w: barFrame.w, h: barFrame.h, pl: barFrame.ps, pr: barFrame.pe, radius: barFrame.radius, ...(black ? {} : bar) } : { abs: [0, 0], w: DESKTOP_W, h: MENU_H, ...bar }}>
        <text className={black ? "text-[13px] font-semibold text-white/90" : "text-[13px] font-semibold text-primary"}>{front === "files" ? "Files" : "Messages"}</text>
        {["File", "Edit", "View", "Window", "Help"].map((m) => <text key={m} className={black ? "text-[13px] text-white/90" : "text-[13px] text-primary"}>{m}</text>)}
        <view className="grow" />
        {black ? null : <>
          <text className="text-xs text-secondary">Window material</text>
          <SegmentedControl options={CHOICES} value={chrome} onChange={setChrome} label="Window material" size="small" testID="mat-desk-chrome" />
        </>}
      </view>
      {/* T127's selection switches, over the wallpaper at the top end, clear of both windows. */}
      <view testID="mat-desk-looks" className="flex flex-col px-3 py-2.5 rounded-xl corner-continuous border-hairline border-line-1" style={{ abs: [DESKTOP_W - 12 - LOOKS_W, barBottom + 12], w: LOOKS_W, ...bar }}>
        {/* With the black bar (T133) the window material's control is here, not on the band: the
            control has no ink for a black band in the light appearance. */}
        {black ? (
          <view className="flex flex-col gap-1 pb-2">
            <text className="text-xs text-secondary">Window material</text>
            <SegmentedControl options={CHOICES} value={chrome} onChange={setChrome} label="Window material" size="small" testID="mat-desk-chrome" />
          </view>
        ) : null}
        <LookSwitches looks={looks} testID="mat-desk-looks" />
      </view>
      <view testID="mat-dock" className="flex flex-row items-end gap-1.5 p-1.5 rounded-[18px] corner-continuous border-hairline border-line-1" style={{ abs: [470, 680], ...bar }}>
        <DockTile $hue="blue" /><DockTile $hue="green" /><DockTile $hue="orange" /><DockTile $hue="violet" />
      </view>
    </view>
  );
}
