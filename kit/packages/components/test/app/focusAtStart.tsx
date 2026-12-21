// A field that asks for the focus at start (test/focus_at_start.py, T353). One bundle, chosen by
// FOCUS_TEST_MODE:
//   first  a window whose field (fs-field) is in its first frame, with shouldAutoFocus
//   later  the same field mounted half a second after the first frame, as an app's field is once
//          its data has loaded
//   taken  another field (fs-other, no shouldAutoFocus) at once, and fs-field 1.5 s later: the
//          check focuses fs-other first, and fs-field must leave it there
//   scoped a field that asks (fs-inside) in a container that ignores focus at start, first in the
//          tree, and fs-field after it outside: fs-field takes the focus, fs-inside does not
// Each field prints what is typed in it ("fs-typed: TEXT", "fs-other-typed: TEXT" on standard
// error).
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

const Preview = tiwi.view`
  gap-3
`;

//
// Component.
//

const App: FC = () => {
  const [isLoaded, setIsLoaded] = useState(MODE === "first");

  useEffect(() => {
    if (isLoaded) return;
    const t = setTimeout(() => setIsLoaded(true), MODE === "taken" ? 1500 : 500);
    return () => clearTimeout(t);
  }, [isLoaded]);

  return (
    <Page>
      {MODE === "scoped" ? (
        <Preview ignoresAutoFocus testID="fs-preview">
          <TextInput label="Inside" shouldAutoFocus testID="fs-inside" onChange={text => console.error(`fs-inside-typed: ${text}`)} />
        </Preview>
      ) : null}
      {MODE === "taken" ? (
        <TextInput label="Other" testID="fs-other" onChange={text => console.error(`fs-other-typed: ${text}`)} />
      ) : null}
      {isLoaded ? (
        <TextInput label="Message" shouldAutoFocus testID="fs-field" onChange={text => console.error(`fs-typed: ${text}`)} />
      ) : null}
    </Page>
  );
};

render(<App />);
