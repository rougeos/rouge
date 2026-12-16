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
