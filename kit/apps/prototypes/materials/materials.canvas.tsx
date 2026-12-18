// Materials (T061): translucent surfaces over a blur of what is behind them in the window, shown
// where the blur is plain to see: a bar over scrolling content, a popup over an image, a sidebar
// over content, the desktop's menu bar and dock over windows and a wallpaper with detail.
//
// Knobs: the blur's radius (the Gaussian's standard deviation, points), the fill's opacity and
// the backdrop's saturation (1: none; macOS materials raise it, without it a blur reads grey).
// Their defaults are today's popup material (`bg-frosted-2 backdrop-blur-popup`: white or #262626
// at 80% over a 30 pt blur, no saturation). The tokens and components are not changed here: the
// last entry puts candidates beside today's values for the owner to choose.
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../files/Files.tsx";
import { Messages } from "../messages/Messages.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

const GROUP = "Materials";
const RADII = [0, 8, 20, 30, 60] as const;
const OPACITIES = [0.3, 0.5, 0.6, 0.7, 0.8, 0.9] as const;
const SATURATIONS = [1, 1.5, 1.8, 2] as const;

/** A material's paint as a style: a fill (light and dark) at `opacity` (one value, or one per
 *  appearance) over a blur of `radius` points with the backdrop's saturation. */
export function material(base: { l: string; d: string }, opacity: number | { l: number; d: number }, radius: number, saturation: number) {
  const hex = (o: number) => Math.round(o * 255).toString(16).padStart(2, "0");
  const o = typeof opacity === "number" ? { l: opacity, d: opacity } : opacity;
  return { fill: { l: `${base.l}${hex(o.l)}`, d: `${base.d}${hex(o.d)}` }, bblur: radius, bsat: saturation };
}
// The two frosted fills' colours (kit/design/theme.css), before their 80%.
export const POPUP = { l: "#ffffff", d: "#262626" };
export const BAR = { l: "#ffffff", d: "#121212" };

function useMaterialKnobs() {
  return useKnobs({
    radius: knob<number>(30, RADII),
    opacity: knob<number>(0.8, OPACITIES),
    saturation: knob<number>(1, SATURATIONS),
  });
}

// ---------------------------------------------------------------- content with detail

// No image element yet: posters of saturated blocks, type and fine lines stand in for photos.
const Swatch = tiwi.view`rounded-lg ${{
  hue: {
    red: "bg-red-500", orange: "bg-orange-400", yellow: "bg-yellow-300", green: "bg-emerald-500",
    teal: "bg-teal-400", blue: "bg-blue-600", indigo: "bg-indigo-500", pink: "bg-pink-500", black: "bg-neutral-900", white: "bg-white",
  },
}}`;
type Hue = "red" | "orange" | "yellow" | "green" | "teal" | "blue" | "indigo" | "pink" | "black" | "white";
const HUES: Hue[] = ["red", "orange", "yellow", "green", "teal", "blue", "indigo", "pink", "black", "white"];
const LINES = Array.from({ length: 24 }, (_, i) => i);

/** A poster `w` by `h`: blocks of colour, large type, and a band of 1 pt lines. */
export function Poster({ w, h, seed = 0, label = "Materials" }: { w: number; h: number; seed?: number; label?: string }) {
  const cols = Math.max(2, Math.round(w / 90)), rows = Math.max(2, Math.round(h / 90));
  const cw = w / cols, rh = h / rows;
  return (
    <view className="bg-linear-to-br from-sky-300 via-rose-200 to-amber-200" style={{ abs: [0, 0], w, h, clip: true }}>
      {Array.from({ length: cols * rows }, (_, i) => {
        const c = i % cols, r = Math.floor(i / cols), k = (i * 7 + seed * 3) % HUES.length;
        const s = 0.35 + ((i * 13 + seed) % 5) * 0.1;
        return <Swatch key={i} $hue={HUES[k]!} style={{ abs: [c * cw + cw * (1 - s) / 2, r * rh + rh * (1 - s) / 2], w: cw * s, h: rh * s }} />;
      })}
      <view className="flex flex-row" style={{ abs: [0, h * 0.42], w, h: 18 }}>
        {LINES.map((i) => <view key={i} className="flex flex-row"><view className="w-px h-[18px] bg-neutral-900" /><view className="w-[3px] h-[18px]" /></view>)}
      </view>
      <text className="text-4xl font-bold text-neutral-900" style={{ abs: [w * 0.08, h * 0.55] }}>{label}</text>
    </view>
  );
}

// ---------------------------------------------------------------- a bar over scrolling content

const CARDS = Array.from({ length: 24 }, (_, i) => i);
const BarTitle = tiwi.text`text-[15px] font-semibold text-primary`;
const BarButton = tiwi.view`flex items-center justify-center h-7 px-3 rounded-lg bg-fill-2`;

function Card({ i }: { i: number }) {
  return (
    <view className="relative rounded-xl overflow-hidden" style={{ w: 200, h: 150 }}>
      <Poster w={200} h={150} seed={i} label={`No. ${i + 1}`} />
    </view>
  );
}

export const BarOverScrolling = entry("Materials: a bar over scrolling content", () => {
  const k = useMaterialKnobs();
  return (
    <view testID="mat-bar-window" className="relative rounded-xl overflow-hidden bg-surface-1 border-hairline border-line-1" style={{ w: 720, h: 480 }}>
      <scroll testID="mat-bar-scroller" style={{ abs: [0, 0], w: 720, h: 480 }}>
        <view className="flex flex-row flex-wrap gap-4 p-4" style={{ w: 720 }}>
          {CARDS.map((i) => <Card key={i} i={i} />)}
        </view>
      </scroll>
      {/* The unified window's bar: content scrolls under it from the first row. */}
      <view testID="mat-bar" className="flex flex-row items-center gap-2 px-4 border-b-hairline border-line-1" style={{ abs: [0, 0], w: 720, h: 52, ...material(BAR, k.opacity, k.radius, k.saturation) }}>
        <BarTitle>Library</BarTitle>
        <view className="grow" />
        <BarButton><text className="text-xs text-primary">Sort</text></BarButton>
        <BarButton><text className="text-xs text-primary">Share</text></BarButton>
      </view>
    </view>
  );
}, { group: GROUP, size: [768, 528] });

// ---------------------------------------------------------------- a popup over an image

const MENU = ["New Folder", "Rename", "Duplicate", "-", "Copy Link", "Export…", "-", "Move to Trash"];
const MenuRow = tiwi.view`flex flex-row items-center h-7 mx-1 ps-2.5 pe-2.5 rounded-lg`;
const MenuSeparator = tiwi.view`h-[0.5px] mx-3.5 my-1 bg-line-1`;

/** A menu's surface and rows (as the Menu component draws them), with a given material. */
export function MenuSurface({ paint, testID }: { paint: Record<string, unknown>; testID?: string }) {
  return (
    <view testID={testID} className="flex flex-col py-1 w-52 rounded-xl corner-continuous border-hairline border-line-1 dark:border-line-2 shadow-[0_4px_12px_rgb(0_0_0/0.12),0_1px_3px_rgb(0_0_0/0.08)]" style={paint}>
      {MENU.map((m, i) => m === "-" ? <MenuSeparator key={i} /> : (
        <MenuRow key={i} className={i === 1 ? "bg-fill-2" : undefined}><text className="text-[13px] text-primary">{m}</text></MenuRow>
      ))}
    </view>
  );
}

export const PopupOverImage = entry("Materials: a popup menu over an image", () => {
  const k = useMaterialKnobs();
  return (
    <view className="relative" style={{ w: 640, h: 420 }}>
      <Poster w={640} h={420} seed={3} label="Weekend" />
      <view style={{ abs: [180, 60] }}><MenuSurface testID="mat-popup" paint={material(POPUP, k.opacity, k.radius, k.saturation)} /></view>
    </view>
  );
}, { group: GROUP, size: [688, 468] });

// ---------------------------------------------------------------- a sidebar over content

const SIDEBAR = ["Home", "Desktop", "Documents", "Downloads", "Pictures", "Music", "Applications"];

export const SidebarOverContent = entry("Materials: a sidebar over content", () => {
  const k = useMaterialKnobs();
  return (
    <view className="relative rounded-xl overflow-hidden border-hairline border-line-1" style={{ w: 720, h: 440 }}>
      <Poster w={720} h={440} seed={5} label="   Gallery" />
      <view testID="mat-sidebar" className="flex flex-col gap-0.5 pt-12 px-2.5" style={{ abs: [0, 0], w: 220, h: 440, ...material(BAR, k.opacity, k.radius, k.saturation) }}>
        <text className="text-xs font-semibold text-tertiary px-2 pb-1">Favorites</text>
        {SIDEBAR.map((s, i) => (
          <view key={s} className={i === 2 ? "flex flex-row items-center h-7 px-2 rounded-md bg-fill-3" : "flex flex-row items-center h-7 px-2 rounded-md"}>
            <text className="text-[13px] text-primary">{s}</text>
          </view>
        ))}
      </view>
      {/* The sidebar's end edge: a hairline (a logical border class is not mapped yet). */}
      <view className="bg-line-1" style={{ abs: [220, 0], w: 0.5, h: 440 }} />
    </view>
  );
}, { group: GROUP, size: [768, 488] });

// ---------------------------------------------------------------- the desktop's bar and dock

const DockTile = tiwi.view`flex items-center justify-center size-12 rounded-xl corner-continuous ${{ hue: { blue: "bg-[#3b82c4]", green: "bg-[#3faa5a]", orange: "bg-orange-400", violet: "bg-violet-500" } }}`;

export const DesktopBarAndDock = entry("Materials: the desktop's menu bar and dock", () => {
  const k = useMaterialKnobs();
  const paint = material(POPUP, k.opacity, k.radius, k.saturation);
  return (
    <view className="relative overflow-hidden" style={{ w: 1200, h: 760 }}>
      <Poster w={1200} h={760} seed={8} label="" />
      <view style={{ abs: [60, 70] }}><Files width={760} height={460} active={false} testID="mat-desk-files" /></view>
      {/* The front window reaches under the dock. */}
      <view style={{ abs: [440, 250] }}><Messages start={4} width={700} height={480} testID="mat-desk-messages" /></view>
      <view testID="mat-menubar" className="flex flex-row items-center gap-4 px-4 border-b-hairline border-line-1" style={{ abs: [0, 0], w: 1200, h: 28, ...paint }}>
        <text className="text-[13px] font-semibold text-primary">Messages</text>
        {["File", "Edit", "Conversation", "Window", "Help"].map((m) => <text key={m} className="text-[13px] text-primary">{m}</text>)}
      </view>
      <view testID="mat-dock" className="flex flex-row items-end gap-1.5 p-1.5 rounded-[18px] corner-continuous border-hairline border-line-1" style={{ abs: [470, 680], ...paint }}>
        <DockTile $hue="blue" /><DockTile $hue="green" /><DockTile $hue="orange" /><DockTile $hue="violet" />
      </view>
    </view>
  );
}, { group: GROUP, size: [1248, 808], db: `${FILES}\n${MESSAGES}`, now: NOW });

// ---------------------------------------------------------------- today and candidates

/** One material as the compare shows it, over a poster: a menu, a toolbar or a sidebar. */
function Sample({ name, note, paint, kind = "menu" }: { name: string; note: string; paint: Record<string, unknown>; kind?: "menu" | "bar" | "sidebar" }) {
  return (
    <view className="flex flex-col gap-2" style={{ w: 280 }}>
      <view className="relative rounded-xl overflow-hidden" style={{ w: 280, h: 300 }}>
        <Poster w={280} h={300} seed={2} label="Aa" />
        {kind === "menu" ? <view style={{ abs: [36, 14] }}><MenuSurface paint={paint} /></view> : null}
        {kind === "bar" ? (
          <view className="flex flex-row items-center px-3 border-b-hairline border-line-1" style={{ abs: [0, 0], w: 280, h: 52, ...paint }}>
            <text className="text-[15px] font-semibold text-primary">Library</text>
          </view>
        ) : null}
        {kind === "sidebar" ? (
          <view className="flex flex-col gap-0.5 pt-4 px-2" style={{ abs: [0, 0], w: 160, h: 300, ...paint }}>
            {SIDEBAR.map((x) => <view key={x} className="flex flex-row items-center h-7 px-2"><text className="text-[13px] text-primary">{x}</text></view>)}
          </view>
        ) : null}
      </view>
      <text className="text-xs font-semibold text-primary">{name}</text>
      <text className="text-xs text-secondary whitespace-normal" style={{ w: 280 }}>{note}</text>
    </view>
  );
}

export interface Candidate { name: string; note: string; base: { l: string; d: string }; opacity: { l: number; d: number }; radius: number; saturation: number }

// macOS 27's menu material inside a window (NSVisualEffectView, `.menu`, within-window blending),
// measured in the macOS test VM over black, white and two mid-saturated blocks (T061): what shows
// of the backdrop is 19% in light and 31% in dark, over a grey of 0.89 (#e3e3e3) and 0.24
// (#3d3d3d); the blurred backdrop's saturation is raised about 1.7 times in light and 1.85 in
// dark; the blur's standard deviation is about 23 pt in light and 25 in dark.
export const CANDIDATES: Candidate[] = [
  { name: "Today", note: "frosted-2: white or #262626 at 80% over a 30 pt blur, no saturation", base: POPUP, opacity: { l: 0.8, d: 0.8 }, radius: 30, saturation: 1 },
  { name: "A: as macOS's menu", note: "#e3e3e3 at 81% (dark: #3d3d3d at 69%) over 24 pt, saturation 1.8: macOS's menu material as measured", base: { l: "#e3e3e3", d: "#3d3d3d" }, opacity: { l: 0.81, d: 0.69 }, radius: 24, saturation: 1.8 },
  { name: "B: today's tint, macOS's blur", note: "white at 80% (dark: #262626 at 70%) over 24 pt, saturation 1.8", base: POPUP, opacity: { l: 0.8, d: 0.7 }, radius: 24, saturation: 1.8 },
  { name: "C: more see-through", note: "white or #262626 at 60% over 30 pt, saturation 1.8", base: POPUP, opacity: { l: 0.6, d: 0.6 }, radius: 30, saturation: 1.8 },
];

// The bar and the sidebar, today and as macOS draws its header and sidebar materials (measured
// the same way: header 16% of the backdrop over white in light, 22% over #2a2a2a in dark, no
// saturation, about 28 pt; sidebar 8% over #e3e3e3 in light, 20% over #3c3c3c in dark, saturation
// about 1.3 and 1.9, 18 and 24 pt).
const BARS = [
  { name: "Toolbar: today", note: "frosted-1: white or #121212 at 80% over a 30 pt blur", kind: "bar" as const, paint: material(BAR, 0.8, 30, 1) },
  { name: "Toolbar: as macOS's header", note: "white at 84% (dark: #2a2a2a at 78%) over 28 pt, no saturation", kind: "bar" as const, paint: material({ l: "#ffffff", d: "#2a2a2a" }, { l: 0.84, d: 0.78 }, 28, 1) },
  { name: "Sidebar: today", note: "chrome: #ececec or #262626, opaque (no blur)", kind: "sidebar" as const, paint: material({ l: "#ececec", d: "#262626" }, 1, 0, 1) },
  { name: "Sidebar: as macOS's sidebar", note: "#e3e3e3 at 92% (dark: #3c3c3c at 80%) over 20 pt, saturation 1.5", kind: "sidebar" as const, paint: material({ l: "#e3e3e3", d: "#3c3c3c" }, { l: 0.92, d: 0.8 }, 20, 1.5) },
];

export const FrostCompare = entry("Materials: frost, today and candidates", () => (
  <view className="flex flex-col gap-6">
    <view className="flex flex-row gap-6">
      {CANDIDATES.map((c) => <Sample key={c.name} name={c.name} note={c.note} paint={material(c.base, c.opacity, c.radius, c.saturation)} />)}
    </view>
    <view className="flex flex-row gap-6">
      {BARS.map((c) => <Sample key={c.name} name={c.name} note={c.note} kind={c.kind} paint={c.paint} />)}
    </view>
  </view>
), { group: GROUP, size: [1240, 840] });

// ---------------------------------------------------------------- frame cost

/** What a blur costs a frame (T061; `tests/bench/blur_frames.mjs`): the whole stage is content
 *  sliding up and down by itself (a renderer loop, no work from the interface per frame), under a
 *  bar across the top or a popup, each a translucent fill over a backdrop blur of the knob's
 *  radius; radius 0 is the same screen without the blur. `bar in a layer`: the content and the bar
 *  inside a parent at 95% opacity (the bar's backdrop is that layer's own drawing); `self`: a
 *  panel of the sliding content that blurs itself. The content slides only with `moving` on (off
 *  by default, so the entry comes to rest like every other); the bench turns it on and sets the
 *  stage's size. */
export const FrameCost = entry("Blur test: frame cost", () => {
  const k = useKnobs({
    radius: knob<number>(30, [0, 8, 20, 30, 60]),
    over: knob<string>("bar", ["bar", "popup", "bar in a layer", "self"]),
    moving: knob<boolean>(false),
  });
  const slide = k.moving ? { loop: { k: "slide", p: 2, to: [0, -0.5] } } : {};
  const paint = { fill: { l: "#ffffffcc", d: "#262626cc" }, ...(k.radius > 0 ? { bblur: k.radius } : {}) };
  const content = (
    <view testID="cost-content" style={{ abs: [0, 0], w: 1600, h: 2400, ...slide }}>
      <Poster w={1600} h={2400} label="Frame cost" />
    </view>
  );
  const bar = <view testID="cost-bar" className="w-full h-13" style={{ abs: [0, 0], ...paint }} />;
  return (
    <view testID="cost-root" className="relative w-full h-full overflow-hidden bg-surface-1">
      {k.over === "bar in a layer" ? (
        <view testID="cost-layer" className="w-full h-full opacity-95" style={{ abs: [0, 0] }}>{content}{bar}</view>
      ) : k.over === "self" ? (
        <>
          {content}
          <view testID="cost-self" className="overflow-hidden rounded-xl" style={{ abs: [120, 80], w: 400, h: 300, ...(k.radius > 0 ? { blur: k.radius } : {}) }}>
            <view style={{ abs: [0, 0], w: 400, h: 2400, ...slide }}><Poster w={400} h={2400} seed={3} label="Self" /></view>
          </view>
        </>
      ) : (
        <>
          {content}
          {k.over === "bar" ? bar : <view testID="cost-popup" className="rounded-xl" style={{ abs: [120, 80], w: 220, h: 300, ...paint }} />}
        </>
      )}
    </view>
  );
}, { group: `${GROUP}/Blur test` });
