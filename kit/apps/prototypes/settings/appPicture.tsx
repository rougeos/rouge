// An app's own icon where a page shows an app (T2891): the dock's picture, in the room of the tile it
// stands for (areaTile.tsx: 28 pt in lists, 40 pt at the top of a page).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { DockPicture } from "../dock/dockPicture.tsx";

//
// Props.
//

interface AppPictureProps {
  readonly app: ApprovedApp;
  readonly size: "medium" | "large";
}

//
// Style.
//

const Room = tiwi.view`
  relative
  shrink-0

  ${{
    size: {
      medium: "size-7",
      large: "size-10",
    },
  }}
`;

//
// Component.
//

const SIDE = { medium: 28, large: 40 } as const;

export const AppPicture: FC<AppPictureProps> = props => {
  const { app, size } = props;

  return (
    <Room role="none" $size={size}>
      <DockPicture of={app} tile={SIDE[size]} />
    </Room>
  );
};
