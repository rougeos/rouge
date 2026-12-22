// Materials (T061): translucent surfaces over a blur of what is behind them in the window, shown
// where the blur is plain to see: a bar over scrolling content, a popup over an image, a sidebar
// over content, the desktop's menu bar and dock over windows and a wallpaper with detail.
//
// Knobs: the blur's radius (the Gaussian's standard deviation, points), the fill's opacity and
// the backdrop's saturation (1: none; macOS materials raise it, without it a blur reads grey).
// Their defaults are today's popup material (`bg-frosted-2 backdrop-blur-popup`: white or #262626
// at 80% over a 30 pt blur, no saturation). The tokens and components are not changed here: the
// last entry puts candidates beside today's values for the owner to choose.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { BAR, CANDIDATES, POPUP, material } from "./material.ts";
import { Poster } from "./poster.tsx";
import { CHROME_MATERIALS, DESKTOP_H, DESKTOP_W } from "./desktop.ts";
import { BAR_FITS, CORNER_CHOICES, type BarFit, type CornerChoice } from "../desktop/screen-corners.ts";
import { CORNER_SCENES, type CornerScene } from "./corners.ts";
import { CornersDesktop } from "./cornersDesktop.tsx";
import { legibilityLine } from "./legibility.ts";
import { Looks } from "./looks.tsx";
import { LOOKS_NOTE, type LookChoice } from "./look-choices.ts";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import { FrostRound } from "./frostRound.tsx";

//
// Types.
//

type Paint = Record<string, unknown>;

interface LookRow {
  readonly name: string;
  readonly list: LookChoice;
  readonly sidebar: LookChoice;
  readonly isActive?: false;
}

//
// Constants.
//

const GROUP = "Lab/Materials";
const RADII = [0, 8, 20, 30, 60] as const;
const OPACITIES = [0.3, 0.5, 0.6, 0.7, 0.8, 0.9] as const;
const SATURATIONS = [1, 1.5, 1.8, 2] as const;

const CARDS = Array.from({ length: 24 }, (_, i) => i);
const MENU = ["New Folder", "Rename", "Duplicate", "-", "Copy Link", "Export…", "-", "Move to Trash"];
const SIDEBAR = ["Home", "Desktop", "Documents", "Downloads", "Pictures", "Music", "Applications"];

// Every selection look at once (look-choices.ts), in Files (the sidebar and the table, three rows
// selected) and Messages (the conversation list), drawn as if each list had the focus; then both
// windows inactive, where every look is the gray fill.
// Book Club and Budget 2026 (a run of two), and Gym Schedule, in the fixture's Documents.
const [SELECTED_A, SELECTED_B, SELECTED_C] = [289, 277, 291];
const LOOK_ROWS: LookRow[] = [
  { name: "Today", list: "today", sidebar: "today" },
  { name: "Gray", list: "fill", sidebar: "today" },
  { name: "Accent (sidebar: Today)", list: "accent", sidebar: "today" },
  { name: "Accent, sidebar Accent", list: "accent", sidebar: "accent" },
  { name: "Tint, sidebar Tint", list: "tint", sidebar: "tint" },
  { name: "Accent and Tint in an inactive window", list: "accent", sidebar: "tint", isActive: false },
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

function useMaterialKnobs() {
  return useKnobs({
    radius: knob<number>(30, RADII),
    opacity: knob<number>(0.8, OPACITIES),
    saturation: knob<number>(1, SATURATIONS),
  });
}

//
// Props.
//

interface CardProps {
  readonly i: number;
}

interface MenuSurfaceProps {
  readonly paint: Paint;
  readonly testID?: string;
}

interface LookRowsProps {
  readonly rows: readonly LookRow[];
}

interface SampleProps {
  readonly name: string;
  readonly note: string;
  readonly paint: Paint;
  readonly kind?: "menu" | "bar" | "sidebar";
}

//
// Style.
//

// A poster's frame: a card in the bar's list, and a sample in the compare.
const Framed = tiwi.view`
  relative
  rounded-xl
  overflow-hidden
`;

const BarWindow = tiwi.view`
  relative
  rounded-xl
  overflow-hidden
  bg-surface-1
  border-hairline
  border-line-1
`;

const Scroller = tiwi.scroll`
  scroll-bar-inset-y-[6.5px]
`;

const Cards = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
  p-4
`;

const Bar = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  px-4
  border-b-hairline
  border-line-1
`;

const BarTitle = tiwi.text`
  text-[15px]
  font-semibold
  text-primary
`;

const BarButton = tiwi.view`
  flex
  items-center
  justify-center
  h-7
  px-3
  rounded-lg
  bg-fill-2
`;

const ButtonText = tiwi.text`
  text-xs
  text-primary
`;

const Spacer = tiwi.view`
  grow
`;

const MenuPanel = tiwi.view`
  flex
  flex-col
  py-1
  w-52
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const MenuRow = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  mx-1
  ps-2.5
  pe-2.5
  rounded-lg

  ${{
    highlighted: "bg-fill-2",
  }}
`;

const MenuSeparator = tiwi.view`
  h-[0.5px]
  mx-3.5
  my-1
  bg-line-1
`;

const ItemText = tiwi.text`
  text-[13px]
  text-primary
`;

const Stage = tiwi.view`
  relative
`;

const SidebarWindow = tiwi.view`
  relative
  rounded-xl
  overflow-hidden
  border-hairline
  border-line-1
`;

const SidebarPane = tiwi.view`
  flex
  flex-col
  gap-0.5
  pt-12
  px-2.5
`;

const SidebarHeading = tiwi.text`
  text-xs
  font-semibold
  text-tertiary
  px-2
  pb-1
`;

const SidebarRow = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  px-2
  rounded-md

  ${{
    selected: "bg-fill-3",
  }}
`;

// The sidebar's end edge: a hairline (a logical border class is not mapped yet).
const SidebarEdge = tiwi.view`
  bg-line-1
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const NoteTitle = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const NoteList = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const Rows = tiwi.view`
  flex
  flex-col
  gap-6
`;

// A look's row, and a sample with its caption.
const Group = tiwi.view`
  flex
  flex-col
  gap-2
`;

const Pair = tiwi.view`
  flex
  flex-row
  gap-10
`;

const Samples = tiwi.view`
  flex
  flex-row
  gap-6
`;

const SampleBar = tiwi.view`
  flex
  flex-row
  items-center
  px-3
  border-b-hairline
  border-line-1
`;

const SampleSidebar = tiwi.view`
  flex
  flex-col
  gap-0.5
  pt-4
  px-2
`;

const SampleRow = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  px-2
`;

const CostRoot = tiwi.view`
  relative
  w-full
  h-full
  overflow-hidden
  bg-surface-1
`;

const CostLayer = tiwi.view`
  w-full
  h-full
  opacity-95
`;

const CostBar = tiwi.view`
  w-full
  h-13
`;

const CostSelf = tiwi.view`
  overflow-hidden
  rounded-xl
`;

const CostPopup = tiwi.view`
  rounded-xl
`;

//
// Component.
//

const Card: FC<CardProps> = props => {
  const { i } = props;
  return (
    <Framed style={{ w: 200, h: 150 }}>
      <Poster w={200} h={150} seed={i} label={`No. ${i + 1}`} />
    </Framed>
  );
};

/** A menu's surface and rows (as the Menu component draws them), with a given material. */
const MenuSurface: FC<MenuSurfaceProps> = props => {
  const { paint, testID } = props;
  return (
    <MenuPanel testID={testID} style={paint}>
      {MENU.map((m, i) => m === "-" ? <MenuSeparator key={i} /> : (
        <MenuRow key={i} $highlighted={i === 1}><ItemText>{m}</ItemText></MenuRow>
      ))}
    </MenuPanel>
  );
};

// Two entries, three looks each: a snapshot is at most about 1100 points tall.
const LookRows: FC<LookRowsProps> = props => {
  const { rows } = props;
  return (
    <Rows>
      <Note style={{ w: 1460 }}>{`${LOOKS_NOTE} Here every list is drawn as if it had the focus.`}</Note>
      {rows.map((r) => (
        <Group key={r.name}>
          <NoteTitle>{r.name}</NoteTitle>
          <Pair>
            <Looks looks={r} hasFocus>
              <Files width={860} height={280} isActive={r.isActive} initialSelection={[SELECTED_A, SELECTED_B, SELECTED_C]} testID={`sel-files-${r.list}-${r.sidebar}${r.isActive === false ? "-inactive" : ""}`} />
              <Looks looks={r.isActive === false ? { list: "tint", sidebar: "tint" } : r} hasFocus>
                <Messages start={4} width={560} height={280} isActive={r.isActive} testID={`sel-messages-${r.list}-${r.sidebar}${r.isActive === false ? "-inactive" : ""}`} />
              </Looks>
            </Looks>
          </Pair>
        </Group>
      ))}
    </Rows>
  );
};

/** One material as the compare shows it, over a poster: a menu, a toolbar or a sidebar. */
const Sample: FC<SampleProps> = props => {
  const { name, note, paint, kind = "menu" } = props;
  return (
    <Group style={{ w: 280 }}>
      <Framed style={{ w: 280, h: 300 }}>
        <Poster w={280} h={300} seed={2} label="Aa" />
        {kind === "menu" ? <view style={{ abs: [36, 14] }}><MenuSurface paint={paint} /></view> : null}
        {kind === "bar" ? (
          <SampleBar style={{ abs: [0, 0], w: 280, h: 52, ...paint }}>
            <BarTitle>Library</BarTitle>
          </SampleBar>
        ) : null}
        {kind === "sidebar" ? (
          <SampleSidebar style={{ abs: [0, 0], w: 160, h: 300, ...paint }}>
            {SIDEBAR.map((x) => <SampleRow key={x}><ItemText>{x}</ItemText></SampleRow>)}
          </SampleSidebar>
        ) : null}
      </Framed>
      <NoteTitle>{name}</NoteTitle>
      <Note style={{ w: 280 }}>{note}</Note>
    </Group>
  );
};

//
// Entries.
//

// ---------------------------------------------------------------- a bar over scrolling content

export const BarOverScrolling = entry("Materials: a bar over scrolling content", () => {
  const k = useMaterialKnobs();
  return (
    <BarWindow testID="mat-bar-window" style={{ w: 720, h: 480 }}>
      {/* The window's 12 pt corners clip the list at both ends of its bar: the bar keeps clear
          of them (12 - 5.5; kit/docs/scrolling.md, "The corner's clearance"). */}
      <Scroller testID="mat-bar-scroller" style={{ abs: [0, 0], w: 720, h: 480 }}>
        <Cards style={{ w: 720 }}>
          {CARDS.map((i) => <Card key={i} i={i} />)}
        </Cards>
      </Scroller>
      {/* The unified window's bar: content scrolls under it from the first row. */}
      <Bar testID="mat-bar" style={{ abs: [0, 0], w: 720, h: 52, ...material(BAR, k.opacity, k.radius, k.saturation) }}>
        <BarTitle>Library</BarTitle>
        <Spacer />
        <BarButton><ButtonText>Sort</ButtonText></BarButton>
        <BarButton><ButtonText>Share</ButtonText></BarButton>
      </Bar>
    </BarWindow>
  );
}, { group: GROUP, size: [768, 528] });

// ---------------------------------------------------------------- a popup over an image

export const PopupOverImage = entry("Materials: a popup menu over an image", () => {
  const k = useMaterialKnobs();
  return (
    <Stage style={{ w: 640, h: 420 }}>
      <Poster w={640} h={420} seed={3} label="Weekend" />
      <view style={{ abs: [180, 60] }}><MenuSurface testID="mat-popup" paint={material(POPUP, k.opacity, k.radius, k.saturation)} /></view>
    </Stage>
  );
}, { group: GROUP, size: [688, 468] });

// ---------------------------------------------------------------- a sidebar over content

export const SidebarOverContent = entry("Materials: a sidebar over content", () => {
  const k = useMaterialKnobs();
  return (
    <SidebarWindow style={{ w: 720, h: 440 }}>
      <Poster w={720} h={440} seed={5} label="   Gallery" />
      <SidebarPane testID="mat-sidebar" style={{ abs: [0, 0], w: 220, h: 440, ...material(BAR, k.opacity, k.radius, k.saturation) }}>
        <SidebarHeading>Favorites</SidebarHeading>
        {SIDEBAR.map((s, i) => (
          <SidebarRow key={s} $selected={i === 2}>
            <ItemText>{s}</ItemText>
          </SidebarRow>
        ))}
      </SidebarPane>
      <SidebarEdge style={{ abs: [220, 0], w: 0.5, h: 440 }} />
    </SidebarWindow>
  );
}, { group: GROUP, size: [768, 488] });

// ---------------------------------------------------------------- the desktop's bar and dock

// Two windows that move by their title bars, their chrome in a material chosen in the menu bar
// (materialsDesktop.tsx); the knobs paint the menu bar and the dock. Under it, the screen's corners to try
// (T133, cornersDesktop.tsx): square by default; rounded, the top bar adapts, and the cases show what
// else meets the corners. Its knobs: corners, topBar, scene. Under those, what the selection
// switches do (T127, look-choices.ts); in the next entry, what each window material is and how its text
// reads (legibility.ts).
export const DesktopBarAndDock = entry("Materials: the desktop's menu bar and dock", () => {
  const k = useKnobs({
    radius: knob<number>(30, RADII),
    opacity: knob<number>(0.8, OPACITIES),
    saturation: knob<number>(1, SATURATIONS),
    corners: knob<CornerChoice>("square", CORNER_CHOICES.map((c) => c.value)),
    topBar: knob<BarFit>("clear", BAR_FITS.map((c) => c.value)),
    scene: knob<CornerScene>("free", CORNER_SCENES.map((c) => c.value)),
  });
  return (
    <Page>
      <CornersDesktop bar={material(POPUP, k.opacity, k.radius, k.saturation)} corner={k.corners} fit={k.topBar} scene={k.scene}
        onCorner={(v) => setKnobs({ corners: v })} onFit={(v) => setKnobs({ topBar: v })} onScene={(v) => setKnobs({ scene: v })} />
      <Note style={{ w: DESKTOP_W }}>{LOOKS_NOTE}</Note>
    </Page>
  );
}, { group: GROUP, size: [DESKTOP_W + 48, DESKTOP_H + 48 + 40 + 60], db: `${FILES}\n${MESSAGES}`, now: NOW });

export const WindowMaterials = entry("Materials: the window materials and their legibility", () => (
  <NoteList style={{ w: 900 }}>
    <NoteTitle style={{ w: 900 }}>The window materials of the desktop's menu bar (above). The contrast of primary / secondary text, at worst, over a white, a mid gray, a black and a saturated backdrop (4.5:1 is the least for text).</NoteTitle>
    {CHROME_MATERIALS.map((c) => (
      <Note key={c.name} style={{ w: 900 }}>{`${c.name}: ${c.note}. Light: ${legibilityLine(c, false)}. Dark: ${legibilityLine(c, true)}.`}</Note>
    ))}
  </NoteList>
), { group: GROUP, size: [948, 560], padding: 24 });

// ---------------------------------------------------------------- the selection, compared

export const SelectionCompare = entry("Materials: selection (compare)", () => <LookRows rows={LOOK_ROWS.slice(0, 3)} />,
  { group: GROUP, size: [1508, 1100], padding: 24, background: "sunken", db: `${FILES}\n${MESSAGES}`, now: NOW });
export const SelectionCompareMore = entry("Materials: selection, continued (compare)", () => <LookRows rows={LOOK_ROWS.slice(3)} />,
  { group: GROUP, size: [1508, 1100], padding: 24, background: "sunken", db: `${FILES}\n${MESSAGES}`, now: NOW });

// ---------------------------------------------------------------- today and candidates

export const FrostCompare = entry("Materials: frost, today and candidates", () => (
  <Rows>
    <Samples>
      {CANDIDATES.map((c) => <Sample key={c.name} name={c.name} note={c.note} paint={material(c.base, c.opacity, c.radius, c.saturation)} />)}
    </Samples>
    <Samples>
      {BARS.map((c) => <Sample key={c.name} name={c.name} note={c.note} kind={c.kind} paint={c.paint} />)}
    </Samples>
  </Rows>
), { group: GROUP, size: [1240, 840] });

// ---------------------------------------------------------------- the frost, to choose

// The design round of T061 (frostRound.tsx): the four surfaces, or the desktop with its windows,
// under one switch (Today, A to H), with sliders for the selected candidate. Light and dark from
// the canvas's appearance.
export const FrostChoose = entry("Materials: frost, choose", () => <FrostRound defaultLook="g" defaultView="windows" defaultBehind="blurred" />,
  { group: GROUP, size: [1248, 990], padding: 24, db: `${FILES}\n${MESSAGES}`, now: NOW });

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
  const bar = <CostBar testID="cost-bar" style={{ abs: [0, 0], ...paint }} />;
  return (
    <CostRoot testID="cost-root">
      {k.over === "bar in a layer" ? (
        <CostLayer testID="cost-layer" style={{ abs: [0, 0] }}>{content}{bar}</CostLayer>
      ) : k.over === "self" ? (
        <>
          {content}
          <CostSelf testID="cost-self" style={{ abs: [120, 80], w: 400, h: 300, ...(k.radius > 0 ? { blur: k.radius } : {}) }}>
            <view style={{ abs: [0, 0], w: 400, h: 2400, ...slide }}><Poster w={400} h={2400} seed={3} label="Self" /></view>
          </CostSelf>
        </>
      ) : (
        <>
          {content}
          {k.over === "bar" ? bar : <CostPopup testID="cost-popup" style={{ abs: [120, 80], w: 220, h: 300, ...paint }} />}
        </>
      )}
    </CostRoot>
  );
}, { group: "Lab/Blur test" });
