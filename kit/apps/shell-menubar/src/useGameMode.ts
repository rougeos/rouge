// The game that has game mode, or had it last and runs still, from the compositor's feed (T1961;
// @rouge-kit/shell-feed): the controller of the bar's sign for it (kit/docs/app-structure.md). What is
// asked of the compositor shows only when it says so. The app's name is the one the launcher has.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { sayOfGameMode, watchGameMode, type GameMode } from "@rouge-kit/shell-feed";
import { apps, useSystemValue, type AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface GameModeController {
  /** Undefined while no game runs that has had it. */
  readonly game: {
    readonly name: string;
    readonly icon: AppIconFile | undefined;
    /** It has the mode now: it fills the screen in front. */
    readonly isOn: boolean;
    /** The person has turned the mode off for it, until it quits. */
    readonly isStopped: boolean;
  } | undefined;
  readonly toggle: () => void;
}

//
// Controller.
//

export const useGameMode = controller(function useGameMode(): GameModeController {
  const [game, setGame] = useState<GameMode | undefined>(undefined);
  // (Not read while there is no game.)
  const installed = useSystemValue(game === undefined ? undefined : apps.names);

  useEffect(() => {
    const watch = watchGameMode(setGame);
    setGame(watch.now);
    return watch.stop;
  }, []);

  const { names, icons } = installed.kind === "value" ? installed.value : {};
  return {
    game: game && { name: names?.get(game.id) || game.id, icon: icons?.get(game.id), isOn: game.isOn, isStopped: game.isStopped },
    toggle: () => {
      if (game !== undefined) {
        sayOfGameMode(game.isStopped ? "allow" : "stop", game.id);
      }
    },
  };
});
