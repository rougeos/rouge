// A question's picture and the display server: some things may happen only once the picture is there.
import { surfacesHanded } from "@rouge-kit/react";

/** Calls `then` once the display server has every surface of the program as it is drawn after this
 *  turn. Returns the way to stop waiting. For an effect of what is to be drawn. */
export function whenHanded(then: () => void): () => void {
  let isStanding = true;
  // False is also said of another surface of the program that went meanwhile: ask again.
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
