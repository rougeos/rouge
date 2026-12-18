// The window frame on a simulated desktop: an active window with a toolbar, inactive windows
// behind it, and the controls with their glyphs shown.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { panelLeft, share, plus } from "@rouge-kit/icons";
import { WindowFrame } from "./windowFrame.tsx";
import { IconButton } from "./iconButton.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { SearchField } from "./SearchField.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { Text } from "./text.tsx";

const SideRow = tiwi.view`h-7 px-2.5 rounded-lg corner-continuous flex flex-row items-center ${{ on: "bg-fill-2" }}`;

function Body({ lines }: { lines: number }) {
  return (
    <view className="flex flex-col gap-2 p-4">
      {Array.from({ length: lines }, (_, i) => <view key={i} className="h-2.5 rounded-full bg-fill-2" style={{ w: 120 + ((i * 53) % 180) }} />)}
    </view>
  );
}

export const Desktop = entry("Windows on a desktop", () => (
  <view className="w-full h-full bg-linear-to-br from-[#3d4a5c] via-[#5b4a6b] to-[#8a6a52]">
    <view className="absolute left-10 top-8">
      <WindowFrame title="Notes (inactive)" isActive={false} width={420} height={300}><Body lines={6} /></WindowFrame>
    </view>
    <view className="absolute left-[520px] top-14">
      <WindowFrame title="Inactive, pointer over its controls: a long title runs to the edge before it is cut" isActive={false} width={360} height={240} shouldShowGlyphs><Body lines={4} /></WindowFrame>
    </view>
    <view className="absolute left-48 top-48">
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
            <view className="w-48"><SearchField variant="light" /></view>
          </Toolbar>
        }
      >
        <view className="flex flex-row h-full">
          <view className="w-44 h-full bg-surface-2 border-r border-line-0 py-2 pl-2 pr-1.75 flex flex-col gap-0.5">
            {["Recents", "Documents", "Downloads", "Pictures"].map((t, i) => (
              <SideRow key={t} $on={i === 1}>
                <Text>{t}</Text>
              </SideRow>
            ))}
          </view>
          <Body lines={8} />
        </view>
      </WindowFrame>
    </view>
  </view>
), { group: "Patterns/Windows", size: "1280x800" });

export const Controls = entry("Window controls", () => (
  <view className="flex flex-col gap-6 p-6">
    <WindowFrame title="Active" width={320} height={90} />
    <WindowFrame title="Pointer over controls" width={320} height={90} shouldShowGlyphs />
    <WindowFrame title="Inactive" isActive={false} width={320} height={90} />
    <WindowFrame title="Inactive, pointer over controls" isActive={false} width={320} height={90} shouldShowGlyphs />
    <WindowFrame title="A long title runs past the center to the edge before it is cut" width={320} height={90} />
  </view>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// The controls at the top end, as a taskbar layout puts them (the desktop prototype's compare,
// Q149): mirrored in order too, close outermost; the title still centred on the window.
export const ControlsAtEnd = entry("Window controls at the end", () => (
  <view className="flex flex-col gap-6 p-6">
    <WindowFrame title="Divided, controls at the end" width={360} height={90} controls="end" testID="end-divided" />
    <WindowFrame title="Pointer over controls" width={360} height={90} controls="end" shouldShowGlyphs />
    <WindowFrame title="Inactive" isActive={false} width={360} height={90} controls="end" />
    <WindowFrame title="Unified" width={360} height={90} controls="end" layout="unified" testID="end-unified" />
    <WindowFrame title="With a toolbar" width={420} height={90} controls="end" toolbar={<SampleToolbar title="With a toolbar" />} testID="end-toolbar" />
    <WindowFrame title="Unified, with a toolbar" width={420} height={90} controls="end" layout="unified" toolbar={<SampleToolbar title="Unified, with a toolbar" />} />
  </view>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// The window's corner (T014): the frame at the window radius (18: macOS 27's corner, measured;
// tokens.md, "Corners"), with a title bar and with a toolbar, the controls on the corner's
// diagonal; and the corner alone, black on white, for the check on drawn pixels
// (test/window-corner.mjs). The 12 pt corner it replaced was compared here until T145.
function SampleToolbar({ title }: { title: string }) {
  return (
    <Toolbar label={title}>
      <ToolbarTitle title={title} />
      <ToolbarSpace />
      <ToolbarGroup label="View"><IconButton icon={plus} label="New" /><IconButton icon={share} label="Share" /></ToolbarGroup>
    </Toolbar>
  );
}

function After({ toolbar, title }: { toolbar?: boolean; title: string }) {
  return (
    <WindowFrame title={title} width={380} height={200} toolbar={toolbar ? <SampleToolbar title={title} /> : undefined} testID={toolbar ? "corner-after-toolbar" : "corner-after-title"}>
      <Body lines={5} />
    </WindowFrame>
  );
}

const Corner = tiwi.view`size-16 bg-black rounded-window corner-continuous`;

export const Corners = entry("Window corners", () => (
  <view className="flex flex-col gap-8 p-8">
    <view className="flex flex-row gap-10">
      <After title="Title bar" />
      <After toolbar title="With a toolbar" />
    </view>
    <view className="flex flex-row gap-6 p-4 bg-white self-start">
      <Corner testID="corner-window" />
    </view>
  </view>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// The lines along a window's edge where it turns the continuous corner (T168): the frame's
// hairline, the outline outside it (the window's shadow draws one in dark: a spread with no
// blur) and the content card's hairline, each as wide all round the corner as on the straight
// edges. A box with the frame's corner, hairline and fill, an outline of the same spread and the
// card inside it, on a flat middle gray, with no blurred shadow so that the lines can be
// measured alone (test/window-edge.mjs); its outline opaque, black and white, so that one is
// the opposite of the hairline in either appearance and both stand out from the gray, and
// none, for the hairline alone.
const EdgeFrame = tiwi.view`
  flex flex-row justify-end items-end w-[200px] h-[110px] pe-2 pb-2
  rounded-window corner-continuous bg-chrome ring-[0.5px] ring-line-2
  ${{ outline: { none: "", black: "shadow-[0_0_0_1px_rgb(0_0_0/1)]", white: "shadow-[0_0_0_1px_rgb(255_255_255/1)]" } }}
`;
const EdgeCard = tiwi.view`w-[150px] h-[70px] rounded-window-card corner-continuous bg-surface-1 ring-[0.5px] ring-line-1`;
const EdgePlate = tiwi.view`p-4 bg-[#808080]`;

export const EdgeLines = entry("Window corners: edge lines", () => (
  <view className="flex flex-row gap-6 p-4">
    <EdgePlate><EdgeFrame $outline="black" testID="edge-lines-black"><EdgeCard testID="edge-lines-black-card" /></EdgeFrame></EdgePlate>
    <EdgePlate><EdgeFrame $outline="white" testID="edge-lines-white"><EdgeCard testID="edge-lines-white-card" /></EdgeFrame></EdgePlate>
    <EdgePlate><EdgeFrame $outline="none" testID="edge-lines-none"><EdgeCard testID="edge-lines-none-card" /></EdgeFrame></EdgePlate>
  </view>
), { group: "Components/Window frame", size: "content", background: "sunken" });
