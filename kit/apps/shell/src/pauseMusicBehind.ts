// The music of a person who goes behind somebody else's desktop is paused (T2489, D265). The base takes the
// speakers from them, and a player does not notice: it would play on into silence, and its place in the song
// would be lost. So every player that plays is paused, once, the way the bar's own Pause does it. Nothing
// starts by itself when they are back: they press Play. Behind their own lock alone the music goes on.
import { log } from "@rouge-kit/react";
import { watchBehind } from "@rouge-kit/shell-feed";
import { player, watch, write } from "@rouge-kit/system";

export const pauseMusicBehind = (): void => {
  // (With no watch there is no helper to ask, whatever the bar shows.)
  watch(player.current, () => {});
  const tell = (isBehind: boolean | undefined) => {
    if (isBehind === true) {
      void write(player.current, { action: "pauseAll" }).then(({ kind }) => {
        if (kind !== "done") log(`[music] not every player said that it paused: ${kind}`);
      });
    }
  };
  tell(watchBehind(tell).now);
};
