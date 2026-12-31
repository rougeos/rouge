// The window frame on a simulated desktop: an active window with a toolbar, inactive windows
// behind it, and the controls with their glyphs shown.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { panelLeft, share, plus } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { IconButton } from "./iconButton.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { SearchField } from "./searchField.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { Text } from "./text.tsx";
import { WindowChromeContext } from "./window-context.ts";


//
// Props.
//

interface BodyProps {
  readonly lines: number;
}

interface SampleToolbarProps {
  readonly title: string;
}

interface AfterProps {
  readonly title: string;
  readonly hasToolbar?: boolean;
}

interface OtherAppProps {
  readonly title: string;
  /** What the app itself is drawn in, whatever the desktop's appearance. */
  readonly isDark: boolean;
}

interface ShadowCaseProps {
  readonly isActive: boolean;
  /** The window is made of the see-through material; otherwise it is opaque. */
  readonly hasMaterial: boolean;
  readonly testID: string;
}

//
// Style.
//

const SideRow = tiwi.view`
  h-7
  px-2.5
  rounded-lg
  corner-continuous
  flex
  flex-row
  items-center

  ${{
    on: "bg-fill-2",
  }}
`;

const Lines = tiwi.view`
  flex
  flex-col
  gap-2
  p-4
`;

const Bar = tiwi.view`
  h-2.5
  rounded-full
  bg-fill-2
`;

const Wallpaper = tiwi.view`
  w-full
  h-full
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const BackPlace = tiwi.view`
  absolute
  left-10
  top-8
`;

const SidePlace = tiwi.view`
  absolute
  left-[520px]
  top-14
`;

const FrontPlace = tiwi.view`
  absolute
  left-48
  top-48
`;

const SearchBox = tiwi.view`
  w-48
`;

const Split = tiwi.view`
  flex
  flex-row
  h-full
`;

const SideList = tiwi.view`
  w-44
  h-full
  bg-surface-2
  border-e
  border-line-0
  py-2
  pl-2
  pr-1.75
  flex
  flex-col
  gap-0.5
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-6
  p-6
`;

// An app of another maker under the desktop's bar: its menus on a ground of its own, in the colors
// that such apps really have at their top edge.
const OtherMenus = tiwi.view`
  h-6
  px-3
  flex
  flex-row
  items-center
  gap-4

  ${{
    dark: "bg-[#2a2e32]",
    light: "bg-[#efefef]",
  }}
`;

const OtherGround = tiwi.view`
  flex-1

  ${{
    dark: "bg-[#141618]",
    light: "bg-white",
  }}
`;

const Desktops = tiwi.view`
  flex
  flex-row
  gap-6
  p-6
`;

const DesktopPlate = tiwi.view`
  flex
  flex-col
  gap-10
  p-10
  overflow-hidden
  bg-surface-3
`;

const Corner = tiwi.view`
  size-16
  bg-black
  rounded-window
  corner-continuous
`;

const CornerPage = tiwi.view`
  flex
  flex-col
  gap-8
  p-8
`;

const CornerPair = tiwi.view`
  flex
  flex-row
  gap-10
`;

const CornerPlate = tiwi.view`
  flex
  flex-row
  gap-6
  p-4
  bg-white
  self-start
`;

// The lines along a window's edge where it turns the continuous corner (T168): the frame's
// hairline, the outline outside it (the window's shadow draws one in dark: a spread with no
// blur) and the content card's hairline, each as wide all round the corner as on the straight
// edges. A box with the frame's corner, hairline and fill, an outline of the same spread and the
// card inside it, on a flat middle gray, with no blurred shadow so that the lines can be
// measured alone (test/window-edge.mjs); its outline opaque, black and white, so that one is
// the opposite of the hairline in either appearance and both stand out from the gray, and
// none, for the hairline alone.
const EdgeFrame = tiwi.view`
  flex
  flex-row
  justify-end
  items-end
  w-[200px]
  h-[110px]
  pe-2
  pb-2
  rounded-window
  corner-continuous
  bg-chrome
  ring-[0.5px]
  ring-line-2

  ${{
    outline: {
      none: "",
      black: "shadow-[0_0_0_1px_rgb(0_0_0/1)]",
      white: "shadow-[0_0_0_1px_rgb(255_255_255/1)]",
    },
  }}
`;

const EdgeCard = tiwi.view`
  w-[150px]
  h-[70px]
  rounded-window-card
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-1
`;

const EdgePlate = tiwi.view`
  p-4
  bg-[#808080]
`;

const EdgeRow = tiwi.view`
  flex
  flex-row
  gap-6
  p-4
`;

// A drawn window's shadow (T490): each window alone on a flat gray plate that is wide enough for its
// shadow and clips it, so that no plate has any of the next one's. The material is a style, as an
// app gives it (WindowChromeContext), and the box made of it alone has no shadow: what a window of
// that material has to look like inside.
const SHADOW_MATERIAL = { fill: { l: "#f2f2f2d6", d: "#1b1b1bd9" }, bblur: 30, bsat: 2.4 };
const SHADOW_WINDOW = { w: 220, h: 130 };

const ShadowPlates = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
  p-4
  w-[1300px]
`;

const ShadowPlate = tiwi.view`
  p-[90px]
  overflow-hidden
  bg-[#808080]
`;

const MaterialAlone = tiwi.view`
  rounded-window
  corner-continuous
`;

//
// Component.
//

const Body: FC<BodyProps> = props => {
  const { lines } = props;
  return (
    <Lines>
      {Array.from({ length: lines }, (_, i) => <Bar key={i} style={{ w: 120 + ((i * 53) % 180) }} />)}
    </Lines>
  );
};


const SampleToolbar: FC<SampleToolbarProps> = props => {
  const { title } = props;
  return (
    <Toolbar label={title}>
      <ToolbarTitle title={title} />
      <ToolbarSpace />
      <ToolbarGroup label="View"><IconButton icon={plus} label="New" /><IconButton icon={share} label="Share" /></ToolbarGroup>
    </Toolbar>
  );
};


const OtherApp: FC<OtherAppProps> = props => {
  const { title, isDark } = props;
  return (
    <WindowFrame title={title} layout="unified" titleBarSize="short" width={360} height={150}>
      <OtherMenus $dark={isDark} $light={!isDark}>
        <Text>File</Text>
        <Text>Edit</Text>
        <Text>View</Text>
      </OtherMenus>
      <OtherGround $dark={isDark} $light={!isDark} />
    </WindowFrame>
  );
};

const After: FC<AfterProps> = props => {
  const { hasToolbar, title } = props;
  return (
    <WindowFrame title={title} width={380} height={200} toolbar={hasToolbar ? <SampleToolbar title={title} /> : undefined} testID={hasToolbar ? "corner-after-toolbar" : "corner-after-title"}>
      <Body lines={5} />
    </WindowFrame>
  );
};


//
// Entries.
//

export const Desktop = entry("Windows on a desktop", () => (
  <Wallpaper>
    <BackPlace>
      <WindowFrame title="Notes (inactive)" isActive={false} width={420} height={300}><Body lines={6} /></WindowFrame>
    </BackPlace>
    <SidePlace>
      <WindowFrame title="Inactive, pointer over its controls: a long title runs to the edge before it is cut" isActive={false} width={360} height={240} shouldShowGlyphs><Body lines={4} /></WindowFrame>
    </SidePlace>
    <FrontPlace>
      <WindowFrame
        title="Files (active)"
        width={620}
        height={380}
        toolbar={
          <Toolbar label="Files">
            <ToolbarTitle title="Files (active)" />
            <ToolbarSpace />
            <ToolbarGroup label="View">
              <IconButton icon={panelLeft} label="Sidebar" />
              <IconButton icon={plus} label="New" />
              <IconButton icon={share} label="Share" />
            </ToolbarGroup>
            <SearchBox><SearchField variant="light" /></SearchBox>
          </Toolbar>
        }
      >
        <Split>
          <SideList>
            {["Recents", "Documents", "Downloads", "Pictures"].map((t, i) => (
              <SideRow key={t} $on={i === 1}>
                <Text>{t}</Text>
              </SideRow>
            ))}
          </SideList>
          <Body lines={8} />
        </Split>
      </WindowFrame>
    </FrontPlace>
  </Wallpaper>
), { group: "Patterns/Windows", size: "1280x800" });

export const Controls = entry("Window controls", () => (
  <Stack>
    <WindowFrame title="Active" width={320} height={90} />
    <WindowFrame title="Pointer over controls" width={320} height={90} shouldShowGlyphs />
    <WindowFrame title="Inactive" isActive={false} width={320} height={90} />
    <WindowFrame title="Inactive, pointer over controls" isActive={false} width={320} height={90} shouldShowGlyphs />
    <WindowFrame title="A long title runs past the center to the edge before it is cut" width={320} height={90} />
  </Stack>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// A window that stays while it is the one place to see work under way (T858): what the person may not
// do is grey, with no glyph and no press.
export const ControlsDisabled = entry("Window controls disabled", () => (
  <Stack>
    <WindowFrame title="Stays" isClosable={false} isMinimizable={false} width={320} height={90} testID="stays" />
    <WindowFrame title="Stays, pointer over controls" isClosable={false} isMinimizable={false} width={320} height={90} shouldShowGlyphs />
    <WindowFrame title="Stays, can be minimized" isClosable={false} width={320} height={90} shouldShowGlyphs />
    <WindowFrame title="Stays, inactive" isActive={false} isClosable={false} isMinimizable={false} width={320} height={90} />
    <WindowFrame title="Stays, controls at the end" isClosable={false} isMinimizable={false} width={320} height={90} controls="end" />
  </Stack>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// The controls at the top end, as a taskbar layout puts them (the desktop prototype's compare,
// Q149): mirrored in order too, close outermost; the title still centred on the window.
export const ControlsAtEnd = entry("Window controls at the end", () => (
  <Stack>
    <WindowFrame title="Divided, controls at the end" width={360} height={90} controls="end" testID="end-divided" />
    <WindowFrame title="Pointer over controls" width={360} height={90} controls="end" shouldShowGlyphs />
    <WindowFrame title="Inactive" isActive={false} width={360} height={90} controls="end" />
    <WindowFrame title="Unified" width={360} height={90} controls="end" layout="unified" testID="end-unified" />
    <WindowFrame title="With a toolbar" width={420} height={90} controls="end" toolbar={<SampleToolbar title="With a toolbar" />} testID="end-toolbar" />
    <WindowFrame title="Unified, with a toolbar" width={420} height={90} controls="end" layout="unified" toolbar={<SampleToolbar title="Unified, with a toolbar" />} />
  </Stack>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// The window's corner (T014): the frame at the window radius (18: macOS 27's corner, measured;
// tokens.md, "Corners"), with a title bar and with a toolbar, the controls on the corner's
// diagonal; and the corner alone, black on white, for the check on drawn pixels
// (test/window-corner.mjs). The 12 pt corner it replaced was compared here until T145.
// The bar of our own windows, and the shorter one the desktop draws over an app that has no frame of
// ours (T828): the same material, line, lights and title.
export const TitleBars = entry("Window title bars", () => (
  <Stack>
    <WindowFrame title="A window of ours" layout="unified" width={420} height={110} />
    <WindowFrame title="A window of another app" layout="unified" titleBarSize="short" width={420} height={110} />
    <WindowFrame title="A window of another app" layout="unified" titleBarSize="short" isActive={false} width={420} height={110} />
  </Stack>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// The desktop's bar follows the app under it, not the person's setting (T1534): an app that stays
// light in dark keeps the light bar, and a dark one has the dark bar in light too.
export const TitleBarsOverApps = entry("Window title bars over apps, light and dark", () => (
  <Desktops>
    {(["light", "dark"] as const).map(desktop => (
      <DesktopPlate key={desktop} appearance={desktop}>
        <Column appearance="light"><OtherApp title="A light app" isDark={false} /></Column>
        <Column appearance="dark"><OtherApp title="A dark app" isDark /></Column>
      </DesktopPlate>
    ))}
  </Desktops>
), { group: "Components/Window frame", size: "content", background: "sunken" });

export const Corners = entry("Window corners", () => (
  <CornerPage>
    <CornerPair>
      <After title="Title bar" />
      <After hasToolbar title="With a toolbar" />
    </CornerPair>
    <CornerPlate>
      <Corner testID="corner-window" />
    </CornerPlate>
  </CornerPage>
), { group: "Components/Window frame", size: "content", background: "sunken" });

const ShadowCase: FC<ShadowCaseProps> = props => {
  const { isActive, hasMaterial, testID } = props;

  return (
    <ShadowPlate testID={`${testID}-plate`}>
      <WindowChromeContext.Provider value={hasMaterial ? { material: SHADOW_MATERIAL } : {}}>
        <WindowFrame title="Window" isActive={isActive} layout="unified" width={SHADOW_WINDOW.w} height={SHADOW_WINDOW.h} testID={testID} />
      </WindowChromeContext.Provider>
    </ShadowPlate>
  );
};

// A drawn window's shadow is all round it, and never under it: seen through the window's material
// it would darken it (T490). Read by test/window-shadow.mjs.
export const ShadowOutside = entry("Window shadow: outside the window only", () => (
  <ShadowPlates>
    <ShadowCase isActive hasMaterial={false} testID="shadow-opaque-active" />
    <ShadowCase isActive={false} hasMaterial={false} testID="shadow-opaque-inactive" />
    <ShadowPlate>
      <MaterialAlone style={{ ...SHADOW_MATERIAL, ...SHADOW_WINDOW }} testID="shadow-material-alone" />
    </ShadowPlate>
    <ShadowCase isActive hasMaterial testID="shadow-material-active" />
    <ShadowCase isActive={false} hasMaterial testID="shadow-material-inactive" />
  </ShadowPlates>
), { group: "Components/Window frame", size: "content" });

export const EdgeLines = entry("Window corners: edge lines", () => (
  <EdgeRow>
    <EdgePlate><EdgeFrame $outline="black" testID="edge-lines-black"><EdgeCard testID="edge-lines-black-card" /></EdgeFrame></EdgePlate>
    <EdgePlate><EdgeFrame $outline="white" testID="edge-lines-white"><EdgeCard testID="edge-lines-white-card" /></EdgeFrame></EdgePlate>
    <EdgePlate><EdgeFrame $outline="none" testID="edge-lines-none"><EdgeCard testID="edge-lines-none-card" /></EdgeFrame></EdgePlate>
  </EdgeRow>
), { group: "Components/Window frame", size: "content", background: "sunken" });
