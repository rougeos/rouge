// The window frame on a simulated desktop: an active window with a toolbar, inactive windows
// behind it, and the controls with their glyphs shown.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { panelLeft, share, plus } from "@rouge-kit/icons";
import { WindowFrame } from "./Window.tsx";
import { IconButton, ToolbarGroup } from "./Button.tsx";
import { SearchField } from "./SearchField.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./Toolbar.tsx";
import { Text } from "./layout.tsx";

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
      <WindowFrame title="Notes (inactive)" active={false} width={420} height={300}><Body lines={6} /></WindowFrame>
    </view>
    <view className="absolute left-[520px] top-14">
      <WindowFrame title="Inactive, pointer over its controls: a long title runs to the edge before it is cut" active={false} width={360} height={240} showGlyphs><Body lines={4} /></WindowFrame>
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
), { group: "Components/Window frame", size: "1280x800" });

export const Controls = entry("Window controls", () => (
  <view className="flex flex-col gap-6 p-6">
    <WindowFrame title="Active" width={320} height={90} />
    <WindowFrame title="Pointer over controls" width={320} height={90} showGlyphs />
    <WindowFrame title="Inactive" active={false} width={320} height={90} />
    <WindowFrame title="Inactive, pointer over controls" active={false} width={320} height={90} showGlyphs />
    <WindowFrame title="A long title runs past the center to the edge before it is cut" width={320} height={90} />
  </view>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// The controls at the top end, as a taskbar layout puts them (the desktop prototype's compare,
// Q149): mirrored in order too, close outermost; the title still centred on the window.
export const ControlsAtEnd = entry("Window controls at the end", () => (
  <view className="flex flex-col gap-6 p-6">
    <WindowFrame title="Divided, controls at the end" width={360} height={90} controls="end" testID="end-divided" />
    <WindowFrame title="Pointer over controls" width={360} height={90} controls="end" showGlyphs />
    <WindowFrame title="Inactive" active={false} width={360} height={90} controls="end" />
    <WindowFrame title="Unified" width={360} height={90} controls="end" layout="unified" testID="end-unified" />
    <WindowFrame title="With a toolbar" width={420} height={90} controls="end" toolbar={<SampleToolbar title="With a toolbar" />} testID="end-toolbar" />
    <WindowFrame title="Unified, with a toolbar" width={420} height={90} controls="end" layout="unified" toolbar={<SampleToolbar title="Unified, with a toolbar" />} />
  </view>
), { group: "Components/Window frame", size: "content", background: "sunken" });

// The window's corner (T014): today's frame, at 12, beside the frame at the window radius (18:
// macOS 27's corner, measured; tokens.md, "Corners"), with and without a toolbar; and the two
// corners alone, black on white, for the check on drawn pixels (test/window-corner.mjs).
const OldShadow = tiwi.view`rounded-xl corner-continuous shadow-dialog`;
const OldFrame = tiwi.view`flex flex-col w-full h-full overflow-hidden rounded-xl corner-continuous bg-surface-1 ring-[0.5px] ring-line-2`;
const OldBar = tiwi.view`flex flex-row items-center shrink-0 border-b border-line-0 bg-surface-2 px-3 pt-px gap-3 ${{ toolbar: { no: "h-[38px]", yes: "h-[52px]" } }}`;
const OldLight = tiwi.view`size-3 rounded-full bg-accent`;
const OldDim = tiwi.view`absolute inset-0 rounded-full ${{ step: { one: "bg-black/18", two: "bg-black/34" } }}`;

function SampleToolbar({ title }: { title: string }) {
  return (
    <Toolbar label={title}>
      <ToolbarTitle title={title} />
      <ToolbarSpace />
      <ToolbarGroup label="View"><IconButton icon={plus} label="New" /><IconButton icon={share} label="Share" /></ToolbarGroup>
    </Toolbar>
  );
}

function Before({ toolbar, title }: { toolbar?: boolean; title: string }) {
  return (
    <OldShadow style={{ w: 380, h: 200 }}>
      <OldFrame>
        <OldBar $toolbar={toolbar ? "yes" : "no"}>
          <view className="flex flex-row gap-2"><OldLight /><OldLight><OldDim $step="one" /></OldLight><OldLight><OldDim $step="two" /></OldLight></view>
          {toolbar ? <SampleToolbar title={title} /> : <view className="flex-1 flex flex-row justify-center"><Text $weight="semibold">{title}</Text></view>}
        </OldBar>
        <Body lines={5} />
      </OldFrame>
    </OldShadow>
  );
}

function After({ toolbar, title }: { toolbar?: boolean; title: string }) {
  return (
    <WindowFrame title={title} width={380} height={200} toolbar={toolbar ? <SampleToolbar title={title} /> : undefined} testID={toolbar ? "corner-after-toolbar" : "corner-after-title"}>
      <Body lines={5} />
    </WindowFrame>
  );
}

const Corner = tiwi.view`size-16 bg-black corner-continuous ${{ r: { today: "rounded-xl", window: "rounded-window" } }}`;

export const Corners = entry("Window corners: compare", () => (
  <view className="flex flex-col gap-8 p-8">
    <view className="flex flex-row gap-10">
      <view className="flex flex-col gap-3"><Text $tone="secondary">Today: 12, controls 12 from the left</Text><Before title="Title bar" /></view>
      <view className="flex flex-col gap-3"><Text $tone="secondary">Window radius 18: macOS 27's corner; controls on its diagonal</Text><After title="Title bar" /></view>
    </view>
    <view className="flex flex-row gap-10">
      <Before toolbar title="With a toolbar" />
      <After toolbar title="With a toolbar" />
    </view>
    <view className="flex flex-row gap-6 p-4 bg-white self-start">
      <Corner $r="today" testID="corner-today" />
      <Corner $r="window" testID="corner-window" />
    </view>
  </view>
), { group: "Components/Window frame", size: "content", background: "sunken" });
