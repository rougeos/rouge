// The one place where a screen tells the accessibility bus what there is to hear (useHeard.ts). Nothing of it
// is drawn.
import { useCallback, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Telling } from "./useHeard.ts";

//
// Props.
//

interface HeardProps {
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
  const { children } = props;
  const place = useRef<HostNode>(null);
  const [told, setTold] = useState<readonly string[]>([]);
  const tell = useCallback((sentence: string) => setTold(were => [...were, sentence]), []);

  // What the parts of one drawing tell is said in one go: a reader may break off the first of two for the next.
  useEffect(() => {
    if (told.length > 0) {
      native.say(place.current!, told.join("\n"));
      setTold([]);
    }
  }, [told]);

  return (
    <Telling.Provider value={tell}>
      {children}
      <Place ref={place} role="none" />
    </Telling.Provider>
  );
};
