// The fonts behind the code font (test/mono_fonts.py; D492). The window opens on ordinary text, with
// no code anywhere. mf-code adds the first code of the process, a line that Commit Mono has whole;
// mf-russian adds one with Cyrillic, which it lacks, and mf-prompt one with the `❯` of prompts, which
// Noto Sans Mono lacks too. The same words at semibold and in italic are with each, for the picture.
import { useState, type FC } from "react";
import { Button } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const PLAIN = "let n != 0 => a -> b :: 0O1lI";
const RUSSIAN = "cargo test: разбирает ввод";
const PROMPT = "~/kit on main ❯ git log ✘";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Buttons = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Text = tiwi.text`
  text-body
  text-primary
`;

const Code = tiwi.text`
  font-mono
  text-code-sm
  text-primary

  ${{
    look: {
      regular: "font-normal",
      semibold: "font-semibold",
      italic: "italic",
    },
  }}
`;

//
// Component.
//

const App: FC = () => {
  const [shown, setShown] = useState<readonly string[]>([]);
  return (
    <Page>
      <Buttons>
        <Button testID="mf-code" onPress={() => setShown(s => [...s, "plain"])}>Code</Button>
        <Button testID="mf-russian" onPress={() => setShown(s => [...s, "russian"])}>Russian</Button>
        <Button testID="mf-prompt" onPress={() => setShown(s => [...s, "prompt"])}>Prompt</Button>
      </Buttons>
      <Text testID="mf-text">An ordinary line, drawn before any code.</Text>
      {shown.flatMap(kind => (["regular", "semibold", "italic"] as const).map(look => (
        <Code key={kind + look} $look={look} testID={`mf-${kind}-${look}`}>{kind === "russian" ? RUSSIAN : kind === "prompt" ? PROMPT : PLAIN}</Code>
      )))}
    </Page>
  );
};

render(<App />);
