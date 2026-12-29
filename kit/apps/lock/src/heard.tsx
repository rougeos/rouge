// The one place where a screen tells the accessibility bus what there is to hear (useHeard.ts). Nothing of it
// is drawn.
import { useCallback, useEffect, useState, type FC, type ReactNode } from "react";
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
  const [told, setTold] = useState<readonly string[]>([]);
  const [said, setSaid] = useState({ sentence: "", number: 0 });
  const tell = useCallback((sentence: string) => setTold(were => [...were, sentence]), []);

  // What the parts of one drawing tell is one announcement: of two in a row only the last is sure to be heard.
  useEffect(() => {
    if (told.length > 0) {
      setSaid(was => ({ sentence: told.join("\n"), number: was.number + 1 }));
      setTold([]);
    }
  }, [told]);

  // A new element each time, so that the same words are heard again.
  return (
    <Telling.Provider value={tell}>
      {children}
      <Place role="none" testID="heard">
        {said.number > 0 ? <Place key={said.number} role="status" aria-label={said.sentence} /> : undefined}
      </Place>
    </Telling.Provider>
  );
};
