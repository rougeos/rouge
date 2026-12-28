// How the large person gives way to the next one. A fade crosses one change. Another change while it runs
// takes the arriving one's place at once, and a letter ends the fade: a name that is still drawn is then
// never another's than the field's. That does not ask the clock whether the fade is over, as it is drawn a
// little after it is asked for: the first letter after a change draws the person at rest.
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
  readonly typings: number;
  /** When the last fade was asked for; undefined: the person has been drawn at rest since. */
  readonly fadedAt: number | undefined;
}

//
// Constants.
//

export const PERSON_FADE_MS = 300;

//
// Controller.
//

/** `typings`: rises as something is typed (`LockState`). */
export const usePersonFade = controller(function usePersonFade(user: string, typings: number): PersonFadeController {
  const drawn = useRef<Drawn>(undefined);
  const last = drawn.current ?? { user, typings, restKey: 0, fadeKey: 0, fadedAt: undefined };
  const now = performance.now();
  const isFading = last.fadedAt !== undefined && now - last.fadedAt < PERSON_FADE_MS;
  const isOther = user !== last.user;

  const next = typings !== last.typings && (last.fadedAt !== undefined || isOther) ? { user, typings, restKey: last.restKey + 1, fadeKey: last.fadeKey, fadedAt: undefined }
    : isOther && !isFading ? { user, typings, restKey: last.restKey, fadeKey: last.fadeKey + 1, fadedAt: now }
    : { ...last, user, typings };

  useLayoutEffect(() => {
    drawn.current = next;
  });

  return { restKey: next.restKey, fadeKey: next.fadeKey };
});
