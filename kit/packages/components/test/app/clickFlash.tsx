// A click that draws a picture of its own between the one before and the one after
// (test/settled.py, `seeded.flash`; T444): the box looks pressed while the button is down, as a control does, and
// the click shows a wide block for 150 ms before the settled picture, as a folder half laid out
// would. The plain box looks pressed the same way and shows its result at once. The settled
// check must accept the pressed look and fail on the block.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const FLASH_MS = 150;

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

const Target = tiwi.view`
  w-24
  h-6
  rounded-md
  bg-fill-3
  active:bg-black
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
  const [phase, setPhase] = useState<"rest" | "flash" | "done">("rest");
  const [isPlainDone, setIsPlainDone] = useState(false);
  const onPlain = () => setIsPlainDone(d => !d);
  const onPress = () => {
    setPhase("flash");
    setTimeout(() => setPhase("done"), FLASH_MS);
  };
  return (
    <Page>
      <Target testID="flash-target" role="button" aria-label="Flash" onPress={onPress} />
      <Target testID="plain-target" role="button" aria-label="Plain" onPress={onPlain} />
      {isPlainDone && <Done />}
      {phase === "flash" && <Block />}
      {phase === "done" && <Done />}
    </Page>
  );
};

render(<App />);
