// A folder's picture at one size (T1907), placed as an app's icon is: the drawing fills its square.
import type { FC } from "react";
import { DockPicture } from "../dock/dockPicture.tsx";
import { folderPicture, type FolderKind, type Look } from "./folder-choices.ts";

//
// Props.
//

interface FolderPictureProps {
  readonly look: Look;
  readonly kind: FolderKind;
  readonly size: number;
}

//
// Component.
//

export const FolderPicture: FC<FolderPictureProps> = props => {
  const { look, kind, size } = props;
  return <view role="none" style={{ w: size, h: size }}><DockPicture path={folderPicture(look, kind)} tile={size} /></view>;
};
