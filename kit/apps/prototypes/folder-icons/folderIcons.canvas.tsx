// The folder's icon (T1907), for the owner to choose: a page for each way to mark Documents, Downloads
// and Projects, with the dock's row over every wallpaper, Files' list and large icons, and every size;
// then the height beside the app icons, every accent, and a download's bar. Made-up names.
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { ACCENTS, ACCENT_IDS, type AccentId } from "./folder-choices.ts";
import type { MarkLook } from "./folder-drawing.ts";
import { FolderAccents } from "./folderAccents.tsx";
import { FolderBars } from "./folderBars.tsx";
import { FolderDocks } from "./folderDocks.tsx";
import { FolderFiles } from "./folderFiles.tsx";
import { FolderSizes } from "./folderSizes.tsx";

//
// Constants.
//

const PAGE = { group: "Prototypes/Folder icons", size: [1404, 704] as [number, number], padding: 0 };

//
// Props.
//

interface FolderIconsProps {
  readonly mark: MarkLook;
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
// Functions.
//

const useAccent = () => ACCENTS[useKnobs({ accent: knob<AccentId>("yellow", ACCENT_IDS) }).accent];
const useMark = () => useKnobs({ mark: knob<MarkLook>("pressed", ["pressed", "cut", "corner"]) }).mark;

//
// Component.
//

const FolderIcons: FC<FolderIconsProps> = props => {
  const { mark } = props;
  const accent = useAccent();
  return (
    <Page>
      <FolderDocks mark={mark} accent={accent.l} />
      <Below>
        <FolderFiles mark={mark} accent={accent} />
        <FolderSizes mark={mark} accent={accent.l} />
      </Below>
    </Page>
  );
};

const Height: FC = () => {
  const accent = useAccent();
  return <Page><FolderSizes mark={useMark()} accent={accent.l} hasFormer /></Page>;
};

const Accents: FC = () => <Page><FolderAccents mark={useMark()} /></Page>;

const DownloadBar: FC = () => {
  const accent = useAccent();
  return <Page><FolderBars mark={useMark()} accent={accent.l} /></Page>;
};

//
// Entries.
//

export const Pressed = entry("Folder icons: 1 Pressed in", () => <FolderIcons mark="pressed" />, PAGE);

export const Cut = entry("Folder icons: 2 Cut out", () => <FolderIcons mark="cut" />, PAGE);

export const Corner = entry("Folder icons: 3 Small, in the corner", () => <FolderIcons mark="corner" />, PAGE);

export const Download = entry("Folder icons: a download under way", () => <DownloadBar />, { ...PAGE, size: [1304, 312] });

export const Heights = entry("Folder icons: the height beside app icons", () => <Height />, { ...PAGE, size: [872, 388] });

export const EveryAccent = entry("Folder icons: every accent", () => <Accents />, { ...PAGE, size: [1264, 976] });
