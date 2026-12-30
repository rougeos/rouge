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
  const [told, setTold] = useState<readonly string[]>([]);
  const tell = useCallback((sentence: string) => setTold(were => [...were, sentence]), []);
  // As the reader comes on, all that is on the screen is said again, after that it is on.
  const isOn = state?.isReaderOn === true;
  const [again, setAgain] = useState(0);
  const wasOn = useRef(isOn);
  const isComing = useRef(false);
  useEffect(() => {
    if (isOn && !wasOn.current) {
      // (At rest nothing is there to say, and it is all said as somebody comes to the screen.)
      isComing.current = !state!.isResting;
      setAgain(n => n + 1);
    }
    wasOn.current = isOn;
  }, [isOn]);
  const telling = useMemo(() => ({ tell, again }), [tell, again]);

  // What the parts of one drawing tell is said in one go: a reader may break off the first of two for the next.
  useEffect(() => {
    if (told.length === 0) {
      return;
    }
    native.say(place.current!, told.join("\n"));
    if (state && isOn) {
      const first = isComing.current ? [t.string`Screen reader on`] : [];
      isComing.current = false;
      sayAloud(state.number, languageTag(currentLanguage()), asSpoken([...first, ...told]));
    }
    setTold([]);
  }, [told]);

  return (
    <Telling.Provider value={telling}>
      {children}
      <Place ref={place} role="none" />
    </Telling.Provider>
  );
};
