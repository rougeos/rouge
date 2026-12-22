// The Materials entry's desktop (T061): the menu bar across the top of a wallpaper and the dock at
// its foot, both in the material (as the desktop prototype paints them), the menu titles in
// primary ink and the status text in secondary.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr } from "@rouge-kit/intl";
import { Row } from "@rouge-kit/components";
import { Poster } from "./poster.tsx";
import { SCENE_H, SCENE_W } from "./materialScene.tsx";

//
// Constants.
//

const MENU_H = 28;
const TITLES = [t`File`, t`Edit`, t`View`, t`Window`, t`Help`];
const TILES = ["blue", "green", "orange", "violet"] as const;

//
// Style.
//

const MenuBar = tiwi(Row)`
  bg-material
  backdrop-material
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

const Spacer = tiwi.view`
  grow
`;

const Status = tiwi.text`
  text-[13px]
  text-secondary
`;

const Clock = tiwi.text`
  text-[13px]
  text-primary
`;

const Dock = tiwi(Row)`
  bg-material
  backdrop-material
  items-end
  gap-1.5
  p-1.5
  rounded-[18px]
  corner-continuous
  border-hairline
  border-line-1
`;

const Tile = tiwi.view`
  size-12
  rounded-xl
  corner-continuous

  ${{
    hue: {
      blue: "bg-[#3b82c4]",
      green: "bg-[#3faa5a]",
      orange: "bg-orange-400",
      violet: "bg-violet-500",
    },
  }}
`;

//
// Component.
//

export const MaterialMenuBar: FC = () => {

  return (
    <>
      <Poster w={SCENE_W} h={SCENE_H} seed={8} label="Desktop" />
      <MenuBar testID="material-menubar" style={{ abs: [0, 0], w: SCENE_W, h: MENU_H }}>
        <AppName><Tr>Files</Tr></AppName>
        {TITLES.map((title, i) => <MenuTitle key={i}>{title}</MenuTitle>)}
        <Spacer />
        <Status><Tr>84%</Tr></Status>
        <Clock><Tr>Tue 9:41</Tr></Clock>
      </MenuBar>
      <Dock testID="material-dock" style={{ abs: [SCENE_W / 2 - 111, SCENE_H - 72] }}>
        {TILES.map((hue) => <Tile key={hue} $hue={hue} />)}
      </Dock>
    </>
  );
};
