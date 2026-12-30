// The sign of game mode (T1961, D441): a game that fills the screen gets more of the computer. It is
// in the bar from the first time the mode is on until the game quits, faint while the mode is off, so
// that the person who has left the game still finds the way to turn it off.
import type { FC } from "react";
import { Menu } from "@rouge-kit/components";
import { gamepad2 } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { StatusItem } from "./statusItem.tsx";
import { useGameMode } from "./useGameMode.ts";

//
// Props.
//

interface GameStatusProps {
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
}

//
// Component.
//

export const GameStatus: FC<GameStatusProps> = props => {
  const { isMenuInitiallyOpen } = props;
  const { game, toggle } = useGameMode();
  if (game === undefined) {
    return undefined;
  }
  const label = game.isOn ? t`Game Mode is on` : t`Game Mode is off`;

  return (
    <Menu
      label={label}
      entries={[{ group: t.string`Game Mode` }, { value: "game", label: game.name, app: { file: game.icon }, isChecked: !game.isStopped }]}
      align="end"
      isInitiallyOpen={isMenuInitiallyOpen}
      testID="menu-bar-game"
      anchor="menu-bar-game-shape"
      trigger={<StatusItem label={label} icon={gamepad2} isFaint={!game.isOn} testID="menu-bar-game-item" />}
      onAction={toggle}
    />
  );
};
