// A password and its repetition as the first setup will ask for them, with the library's field, for the
// walk with the screen reader (orca-walk.py). `WALK_PLAIN` makes the fields ordinary ones: the walk must
// then hear the letters, which shows that its check of the marker can fail (T2710).
import type { FC } from "react";
import { render, usePassword, Window } from "@rouge-kit/react";
import { Button, Column, PasswordInput, TextInput, WindowFrame } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  p-6
`;

//
// Component.
//

const Fields: FC = () => {
  const password = usePassword();
  const again = usePassword({ repeats: password });
  return (
    <Window initialSize={{ width: 480, height: 320 }} onClose={() => {}}>
      <WindowFrame title="Account" isAppWindow>
        <Page>
          {process.env.WALK_PLAIN ? (
            <TextInput label="Password" shouldAutoFocus />
          ) : (
            <PasswordInput label="Password" password={password} shouldAutoFocus />
          )}
          <PasswordInput label="Password again" password={again} />
          <Button>Continue</Button>
        </Page>
      </WindowFrame>
    </Window>
  );
};

render(<Fields />);
