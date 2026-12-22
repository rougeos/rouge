// Clicks that draw a picture of their own between the one before and the one after, for the
// settled check's seeded cases (test/settled.py, `seeded`; T444). Each target has no pressed
// look, so a click on the plain one goes from the picture before to its result and nothing else:
// - flash: a wide block for 150 ms, then the result;
// - return: the result, the picture before again after 200 ms, then the result after 200 more
//   (old, new, old, new);
// - half: from the press to the release, a block where the result will be, as a listing half
//   laid out would; the release shows the result.
// The settled check must fail on the first three and pass on the plain one.
import { useState, type FC } from "react";
import { render, type TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const FLASH_MS = 150;
const RETURN_MS = 200;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Targets = tiwi.view`
  flex
  flex-row
  gap-3
`;

const Target = tiwi.view`
  w-16
  h-6
  rounded-md
  bg-fill-3
`;

const Block = tiwi.view`
  w-64
  h-24
  bg-black
`;

const Done = tiwi.view`
  w-24
  h-24
  bg-fill-2
`;

//
// Component.
//

const App: FC = () => {
  const [phase, setPhase] = useState<"rest" | "block" | "done">("rest");
  const onFlash = () => {
    setPhase("block");
    setTimeout(() => setPhase("done"), FLASH_MS);
  };
  const onReturn = () => {
    setPhase("done");
    setTimeout(() => setPhase("rest"), RETURN_MS);
    setTimeout(() => setPhase("done"), 2 * RETURN_MS);
  };
  const onHalfTrack = (e: TrackEvent) => {
    if (e.phase === "down") setPhase("block");
  };
  const onHalf = () => setPhase("done");
  const onPlain = () => setPhase(p => (p === "done" ? "rest" : "done"));
  return (
    <Page>
      <Targets>
        <Target testID="flash-target" role="button" aria-label="Flash" onPress={onFlash} />
        <Target testID="return-target" role="button" aria-label="Return" onPress={onReturn} />
        <Target testID="half-target" role="button" aria-label="Half" onTrack={onHalfTrack} onPress={onHalf} />
        <Target testID="plain-target" role="button" aria-label="Plain" onPress={onPlain} />
      </Targets>
      {phase === "block" && <Block />}
      {phase === "done" && <Done />}
    </Page>
  );
};

render(<App />);
