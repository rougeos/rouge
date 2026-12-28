// The four folders at the end of the dock, over every wallpaper (T1907):
// whether each stands out from the material, and beside the app icons before it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { WALLPAPER_IDS } from "../materials/wallpaper-tint.ts";
import { FolderDock } from "./folderDock.tsx";
import type { MarkLook } from "./folder-drawing.ts";

//
// Props.
//

interface FolderDocksProps {
  readonly mark: MarkLook;
  readonly accent: string;
}

//
// Style.
//

const Docks = tiwi(Row)`
  flex-wrap
  gap-4
`;

//
// Component.
//

export const FolderDocks: FC<FolderDocksProps> = props => {
  const { mark, accent } = props;
  return <Docks>{WALLPAPER_IDS.map(id => <FolderDock key={id} mark={mark} accent={accent} wallpaper={id} />)}</Docks>;
};
