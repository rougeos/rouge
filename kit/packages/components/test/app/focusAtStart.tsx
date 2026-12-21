// A field that asks for the focus at start (test/focus_at_start.py, T353). One bundle, chosen by
// FOCUS_TEST_MODE:
//   first  a window whose field (fs-field) is in its first frame, with shouldAutoFocus
//   later  the same field mounted half a second after the first frame, as an app's field is once
//          its data has loaded
// Each field prints what is typed in it ("fs-typed: TEXT" on standard error).
import { useEffect, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { TextInput } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const MODE = process.env.FOCUS_TEST_MODE ?? "first";

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-6
  gap-3
`;

//
// Component.
//

const App: FC = () => {
  const [isLoaded, setIsLoaded] = useState(MODE === "first");

  useEffect(() => {
    if (isLoaded) return;
    const t = setTimeout(() => setIsLoaded(true), 500);
    return () => clearTimeout(t);
  }, [isLoaded]);

  return (
    <Page>
      {isLoaded ? (
        <TextInput label="Message" shouldAutoFocus testID="fs-field" onChange={text => console.error(`fs-typed: ${text}`)} />
      ) : null}
    </Page>
  );
};

render(<App />);
