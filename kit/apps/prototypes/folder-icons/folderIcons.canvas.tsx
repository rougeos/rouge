// The folder's icon (T1907), for the owner to choose: a page for each look, all with the dock's
// row over every wallpaper, Files' list and grid, and every size. Made-up names.
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import type { Accent, Look } from "./folder-choices.ts";
import { FolderBars } from "./folderBars.tsx";
import { FolderDocks } from "./folderDocks.tsx";
import { FolderFiles } from "./folderFiles.tsx";
import { FolderSizes } from "./folderSizes.tsx";

//
// Constants.
//

const PAGE = { group: "Prototypes/Folder icons", size: [1388, 704] as [number, number], padding: 0 };

//
// Props.
//

interface FolderIconsProps {
  readonly look: Look;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-6
  bg-window-content
`;

const Below = tiwi(Row)`
  items-start
  gap-8
`;

//
// Component.
//

const FolderIcons: FC<FolderIconsProps> = props => {
  const { look } = props;
  const { accent } = useKnobs({ accent: knob<Accent>("yellow", ["yellow", "blue"]) });

  return (
    <Page>
      <FolderDocks look={look} />
      <Below>
        <FolderFiles look={look} accent={accent} />
        <FolderSizes look={look} />
      </Below>
    </Page>
  );
};

const DownloadBar: FC = () => {
  const { look } = useKnobs({ look: knob<Look>("front-tab", ["front-tab", "front-tab-green", "pocket"]) });
  return <Page><FolderBars look={look} /></Page>;
};

//
// Entries.
//

export const FrontTab = entry("Folder icons: 1 Front tab", () => <FolderIcons look="front-tab" />, PAGE);

export const FrontTabColors = entry("Folder icons: 1 Front tab, a color for each kind", () => <FolderIcons look="front-tab-colors" />, PAGE);

export const FrontTabGreen = entry("Folder icons: 1 Front tab, green", () => <FolderIcons look="front-tab-green" />, PAGE);

export const Pocket = entry("Folder icons: 2 Pocket", () => <FolderIcons look="pocket" />, PAGE);

export const Download = entry("Folder icons: a download under way", () => <DownloadBar />, { ...PAGE, size: [1120, 592] });
