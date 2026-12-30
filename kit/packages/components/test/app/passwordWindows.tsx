// A password field in a window of its own that shows its letters when a button of another window says so
// (test/password.py, T1897): the field's window hears of it apart from the one that asked.
import { useState, type FC } from "react";
import { render, usePassword, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, PasswordInput } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-3
  p-6
  bg-surface-1
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const App: FC = () => {
  const password = usePassword();
  const [isRevealed, setIsRevealed] = useState(false);
  const said = isRevealed ? "yes" : "no";

  return (
    <>
      <Window id="main" title="Main" onClose={() => undefined}>
        <Page>
          <Button testID="do-reveal" onPress={() => setIsRevealed(before => !before)}>Reveal</Button>
          <Readout testID="out-revealed" role="status" aria-label={`out-revealed=${said}`}>{said}</Readout>
        </Page>
      </Window>
      <Window id="other" title="Other" onClose={() => undefined}>
        <Page>
          <PasswordInput testID="field" label="Password" password={password} isRevealed={isRevealed} shouldAutoFocus />
        </Page>
      </Window>
    </>
  );
};

render(<App />);
