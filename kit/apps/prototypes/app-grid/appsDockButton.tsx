// The dock's Apps button (T204): the place every candidate opens from with the pointer (Launchpad's
// and macOS 26's Apps icon in the Dock, GNOME's Show Apps at the end of the dash, Windows' Start
// button), at the dock's start, the dock's 48 pt tile on the fill with the grid glyph. A press
// opens the launcher; while it is open the launcher's backdrop lies over it, so the same press
// closes it. A real shell also opens it from a key (ours to choose: Super, as GNOME and
// Windows), which the canvas cannot send.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { layoutGrid } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Props.
//

interface AppsDockButtonProps {
  readonly isOpen: boolean;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Tile = tiwi.view`
  flex
  items-center
  justify-center
  size-12
  rounded-xl
  corner-continuous
  text-primary
  bg-fill-3
  active:bg-fill-4
`;

//
// Component.
//

export const AppsDockButton: FC<AppsDockButtonProps> = props => {
  const { isOpen, testID, onPress } = props;

  return (
    <Tile role="button" aria-label={strings.openApps} aria-expanded={isOpen} aria-haspopup="dialog" testID={testID} onPress={onPress}>
      <Icon icon={layoutGrid} size={26} stroke={1.75} />
    </Tile>
  );
};
