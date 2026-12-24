// An app of two windows that has nothing to do (test/rest.py; T1086), named First and Second. By
// REST_DOES=moves a ring turns in the second until its button is pressed; the renderer turns it, so
// the app's thread has nothing to do. The app listens to no key and to no move of the pointer:
// those only the backend sees.
import { useState, type FC } from "react";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "../../src/index.ts";

//
// Constants.
//

const SIZE = { width: 400, height: 300 };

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

const Turning = tiwi.view`
  size-6
  rounded-full
  border-2
  border-line-2
  animate-spin
`;

//
// Component.
//

const App: FC = () => {
  const [isFirstOpen, setFirstOpen] = useState(true);
  const [isSecondOpen, setSecondOpen] = useState(true);
  const [isTurning, setTurning] = useState(process.env.REST_DOES === "moves");

  return (
    <>
      {isFirstOpen && (
        <Window id="first" title="First" initialSize={SIZE} onClose={() => setFirstOpen(false)}>
          <Page><Button testID="close" onPress={() => setFirstOpen(false)}>Close</Button></Page>
        </Window>
      )}
      {isSecondOpen && (
        <Window id="second" title="Second" initialSize={SIZE} onClose={() => setSecondOpen(false)}>
          <Page>
            <Button testID="stop" onPress={() => setTurning(false)}>Stop</Button>
            {isTurning && <Turning testID="ring" />}
          </Page>
        </Window>
      )}
    </>
  );
};

render(<App />);
