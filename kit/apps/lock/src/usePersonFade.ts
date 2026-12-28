// How the large person gives way to the next one. A fade crosses one change. Another change while it runs
// takes the arriving one's place at once, and a letter ends the fade: a name that is still drawn is then
// never another's than the field's.
import { useLayoutEffect, useRef } from "react";
import { controller } from "@rouge-kit/react";

//
// Types.
//

export interface PersonFadeController {
  /** The key of the box around the `CrossFade`: with another one the person is drawn at rest. */
  readonly restKey: number;
  /** The `CrossFade`'s `contentKey`: with another one it crosses to the person. */
  readonly fadeKey: number;
}

// Written once a render is committed, so that one React throws away changes nothing.
interface Drawn extends PersonFadeController {
  readonly user: string;
  readonly fadedAt: number;
}

//
// Constants.
//

export const PERSON_FADE_MS = 300;

//
// Controller.
//

export const usePersonFade = controller(function usePersonFade(user: string, typed: number): PersonFadeController {
  const drawn = useRef<Drawn>(undefined);
  const last = drawn.current ?? { user, restKey: 0, fadeKey: 0, fadedAt: -Infinity };
  const now = performance.now();
  const isFading = now - last.fadedAt < PERSON_FADE_MS;
  const isOther = user !== last.user;

  const next = typed > 0 && (isFading || isOther) ? { user, restKey: last.restKey + 1, fadeKey: last.fadeKey, fadedAt: -Infinity }
    : isOther && !isFading ? { user, restKey: last.restKey, fadeKey: last.fadeKey + 1, fadedAt: now }
    : { ...last, user };

  useLayoutEffect(() => {
    drawn.current = next;
  });

  return { restKey: next.restKey, fadeKey: next.fadeKey };
});
