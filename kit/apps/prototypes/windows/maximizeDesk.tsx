// The desktop of the maximizing page (T2752): the wallpaper, the menu bar, the dock, and one
// window of ours with text in it, drawn as a moment of maximize.ts says.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { AppIcon } from "@rouge-kit/components";
import { approvedIcon, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { Messages } from "../messages/messages.tsx";
import { MATERIAL } from "../materials/material.ts";
import { Poster } from "../materials/poster.tsx";
import { DESK_H, DESK_W, DOCK_H, MENU_H, type Frame } from "./maximize.ts";

//
// Constants.
//

const DOCKED: ApprovedApp[] = ["Files", "Browser", "Messages", "Notes", "Music", "Settings"];
const TILE = 52, GAP = 6, PAD = 6;
const DOCK_W = DOCKED.length * TILE + (DOCKED.length - 1) * GAP + 2 * PAD;

//
// Props.
//

export interface MaximizeDeskProps {
  readonly frames: readonly Frame[];
  readonly onZoom: () => void;
  readonly testID: string;
}

//
// Style.
//

const Desk = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
`;

const Window = tiwi.view`
  overflow-hidden
  bg-surface-1
  shadow-2xl
  corner-continuous
`;

const MenuBar = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
  px-4
  border-b-hairline
  border-line-1
`;

const AppName = tiwi.text`
  text-[13px]
  font-semibold
  text-primary
`;

const MenuTitle = tiwi.text`
  text-[13px]
  text-primary
`;

const Dock = tiwi.view`
  flex
  flex-row
  items-center
  gap-1.5
  p-1.5
  rounded-[18px]
  corner-continuous
  border-hairline
  border-line-1
`;

//
// Component.
//

export const MaximizeDesk: FC<MaximizeDeskProps> = props => {
  const { frames, onZoom, testID } = props;
  return (
    <Desk testID={testID} style={{ w: DESK_W, h: DESK_H }}>
      <Poster w={DESK_W} h={DESK_H} seed={8} label="" />
      {frames.map((frame, i) => (
        <Window key={i} style={{ abs: [frame.rect.x, frame.rect.y], w: frame.rect.w, h: frame.rect.h, radius: frame.radius, opacity: frame.opacity }}>
          {frame.layers.map((layer) => (
            <view key={layer.key} style={{ abs: [layer.dx, layer.dy], w: layer.w, h: layer.h, opacity: layer.opacity, clip: true, scaleX: layer.sx, scaleY: layer.sy, transformOrigin: "0% 0%" }}>
              <Messages width={layer.w} height={layer.h} testID={`mx-${layer.key}`} onZoom={onZoom} />
            </view>
          ))}
        </Window>
      ))}
      <MenuBar style={{ abs: [0, 0], w: DESK_W, h: MENU_H, ...MATERIAL }}>
        <AppName>Messages</AppName>
        {["File", "Edit", "View", "Window", "Help"].map((m) => <MenuTitle key={m}>{m}</MenuTitle>)}
      </MenuBar>
      <Dock style={{ abs: [(DESK_W - DOCK_W) / 2, DESK_H - DOCK_H + 5], w: DOCK_W, ...MATERIAL }}>
        {DOCKED.map((app) => <AppIcon key={app} icon={approvedIcon(app)} size={TILE} />)}
      </Dock>
    </Desk>
  );
};
