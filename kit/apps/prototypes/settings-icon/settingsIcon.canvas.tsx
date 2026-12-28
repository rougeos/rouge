// Settings' icon (T2310), for the owner to choose: all of them side by side over every wallpaper,
// then a page for each in the whole dock.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { APPS, KEPT } from "../dock/dock-apps.ts";
import { folderPicture } from "../folder-icons/folder-choices.ts";
import { WALLPAPER_IDS } from "../materials/wallpaper-tint.ts";
import { ContrastTable } from "./contrastTable.tsx";
import { DockStrip } from "./dockStrip.tsx";
import { IconSizes } from "./iconSizes.tsx";
import { FILES, OPTIONS, OPTION_IDS, TODAY, type OptionId } from "./settings-choices.ts";

//
// Constants.
//

const PAGE = { group: "Prototypes/Settings icon", size: [1388, 704] as [number, number], padding: 0 };

const CHOICES = OPTION_IDS.map(id => OPTIONS[id]);
/** Today's, the options, and Files' blue at the end: what they are measured against. */
const COMPARED = [TODAY, ...CHOICES, FILES];
const FOLDERS = [folderPicture("front-tab", "plain"), folderPicture("front-tab", "downloads")];

//
// Props.
//

interface OneIconProps {
  readonly id: OptionId;
}

//
// Style.
//

const Page = tiwi(Row)`
  items-start
  gap-8
  p-6
  bg-window-content
`;

const Side = tiwi(Column)`
  gap-6
`;

const Docks = tiwi(Column)`
  gap-3
`;

//
// Component.
//

const AllIcons: FC = () => (
  <Page>
    <Docks>
      {WALLPAPER_IDS.map(id => <DockStrip key={id} wallpaper={id} apps={[APPS.terminal.icon, ...COMPARED.map(icon => icon.picture)]} folders={[]} />)}
    </Docks>
    <Side>
      <IconSizes pictures={[TODAY, ...CHOICES].map(icon => icon.picture)} />
      <ContrastTable icons={COMPARED} />
    </Side>
  </Page>
);

const OneIcon: FC<OneIconProps> = props => {
  const { id } = props;
  const icon = OPTIONS[id];
  return (
    <Page>
      <Docks>
        {WALLPAPER_IDS.map(wallpaper => (
          <DockStrip key={wallpaper} wallpaper={wallpaper} apps={KEPT.map(app => (app === "settings" ? icon.picture : APPS[app].icon))} folders={FOLDERS} />
        ))}
      </Docks>
      <Side>
        <IconSizes pictures={[icon.picture, TODAY.picture]} />
        <ContrastTable icons={[icon, TODAY, FILES]} />
      </Side>
    </Page>
  );
};

//
// Entries.
//

export const All = entry("Settings icon: all side by side", () => <AllIcons />, PAGE);

export const Edge = entry("Settings icon: 1 A darker edge", () => <OneIcon id="edge" />, PAGE);

export const Deeper = entry("Settings icon: 2 One step deeper", () => <OneIcon id="deeper" />, PAGE);

export const Deepest = entry("Settings icon: 3 Two steps deeper", () => <OneIcon id="deepest" />, PAGE);

export const BlueGray = entry("Settings icon: 4 Blue-gray", () => <OneIcon id="blue-gray" />, PAGE);

export const Slate = entry("Settings icon: 5 Slate blue", () => <OneIcon id="slate" />, PAGE);
