// The one place where a screen tells what there is to hear (useHeard.ts): the accessibility bus, and, where it
// is given the lock's state, the compositor's voice. Nothing of it is drawn.
import { useCallback, useEffect, useMemo, useRef, useState, type FC, type ReactNode } from "react";
import { currentLanguage, languageTag, t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { sayAloud, type LockState } from "./lockLine.ts";
import { asSpoken, Telling } from "./useHeard.ts";

//
// Props.
//

interface HeardProps {
  /** The state that the screen is drawn by, where the compositor speaks for it: the locked screen and the
   *  sign-in screen. Undefined: the bus alone, as over the open desktop, where the screen reader reads. */
  readonly state?: LockState;
  readonly children: ReactNode;
}

//
// Style.
//

// Of the window that the words are said in.
const Place = tiwi.view`
  absolute
  w-0
  h-0
`;

//
// Component.
//

export const Heard: FC<HeardProps> = props => {
  const { state, children } = props;
  const place = useRef<HostNode>(null);
  // What the parts have told and nobody has passed on yet, each with the number of the state it was drawn from.
  const queue = useRef<{ readonly of: number; readonly sentence: string }[]>([]);
  const [count, setCount] = useState(0);
  const tell = useCallback((of: number, sentence: string) => {
    queue.current.push({ of, sentence });
    setCount(n => n + 1);
  }, []);
  // As the reader comes on, all that is on the screen is said again, after that it is on. The parts hear of it
  // in the same drawing.
  const turn = state?.readerTurn;
  const [again, setAgain] = useState(turn);
  if (turn !== undefined && turn !== again) {
    setAgain(turn);
  }
  const wasTurn = useRef(turn);
  const isComing = useRef(false);
  useEffect(() => {
    if (turn === undefined) {
      isComing.current = false;
    } else if (turn !== wasTurn.current) {
      // (At rest nothing is there to say, and it is all said as somebody comes to the screen.)
      isComing.current = !state!.isResting;
    }
    wasTurn.current = turn;
  }, [turn]);
  const number = state?.number ?? 0;
  const telling = useMemo(() => ({ tell, number, again }), [tell, number, again]);

  // What the parts of one drawing tell is said in one go: a reader may break off the first of two for the next.
  useEffect(() => {
    // (Of one that was told twice, the later.)
    const all = queue.current.splice(0);
    const told = all.filter((one, i) => !all.slice(i + 1).some(later => later.sentence === one.sentence));
    if (told.length === 0) {
      return;
    }
    native.say(place.current!, told.map(one => one.sentence).join("\n"));
    if (turn !== undefined) {
      for (const of of new Set(told.map(one => one.of))) {
        const first = isComing.current ? [t.string`Screen reader on`] : [];
        isComing.current = false;
        sayAloud(of, languageTag(currentLanguage()), asSpoken([...first, ...told.filter(one => one.of === of).map(one => one.sentence)]));
      }
    }
  }, [count]);

  // What was said last stays in the accessibility tree: on the open desktop that is a line of a screen that is
  // not there. A mark that nobody hears takes its place.
  const isDesktopOpen = state?.stage === "open";
  useEffect(() => {
    if (isDesktopOpen) {
      native.say(place.current!, "\u200b");
    }
  }, [isDesktopOpen]);

  return (
    <Telling.Provider value={telling}>
      {children}
      <Place ref={place} role="none" />
    </Telling.Provider>
  );
};
