// A question's picture and the display server: some things may happen only once the picture is there.
import { surfacesHanded } from "@rouge-kit/react";

/** Calls `then` once the display server has every surface of the program as it is drawn after this
 *  turn. Returns the way to stop waiting. For an effect of what is to be drawn. */
export function whenHanded(then: () => void): () => void {
  let isStanding = true;
  // surfacesHanded has asked for a while by then: a surface that cannot be drawn for longer, one under
  // another for one, or another surface of the program that went meanwhile. The effect is not run
  // again, so it is asked for as long as it stands.
  const ask = () => void surfacesHanded().then(({ isHanded }) => {
    if (!isStanding) {
      return;
    }
    if (isHanded) {
      then();
    } else {
      ask();
    }
  });
  ask();
  return () => {
    isStanding = false;
  };
}
