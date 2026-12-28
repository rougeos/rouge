// A window whose app gives its size (test/app_size.py, T2309; `<Window size>`). One form is one
// color, edge to edge, and both change in one commit, so that a frame with one form's color at
// another's size is seen for what it is. It is the app's only window.
//
// PARENT: the handle of the window it belongs to, or nothing. APP_OUT: a line for each thing it hears.
import { appendFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render, Window, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextInput } from "../../src/index.ts";

//
// Constants.
//

const PARENT = process.env.PARENT || undefined;
const OUT = process.env.APP_OUT ?? "";
const COMPACT: WindowSize = { width: 440, height: 175 };
const WITH_ERROR: WindowSize = { width: 440, height: 197 };
const BROWSE: WindowSize = { width: 680, height: 480 };
const SCREEN: WindowSize = { width: 9000, height: 9000 };

const say = (...line: unknown[]) => appendFileSync(OUT, JSON.stringify(line) + "\n");

type Form = "compact" | "error" | "browse";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full

  ${{
    form: {
      compact: "bg-[#c02020]",
      error: "bg-[#208040]",
      browse: "bg-[#2040c0]",
    },
  }}
`;

const Buttons = tiwi.view`
  flex
  flex-row
  gap-1
`;

const Button = tiwi.view`
  w-[24px]
  h-[20px]
`;

//
// Component.
//

const App: FC = () => {
  const [form, setForm] = useState<Form>("compact");
  const [browse, setBrowse] = useState(BROWSE);
  const [given, setGiven] = useState<WindowSize | undefined>(undefined);
  const [isGiven, setIsGiven] = useState(true);
  const [isRenamed, setIsRenamed] = useState(false);

  useEffect(() => say("mounted"), []);

  const size = given ?? { compact: COMPACT, error: WITH_ERROR, browse }[form];
  const show = (next: Form) => {
    setForm(next);
    setGiven(undefined);
    setIsGiven(true);
  };
  const keep = (next: WindowSize) => {
    say("told", next.width, next.height);
    if (form === "browse") setBrowse(next);
  };

  return (
    <Window parent={PARENT ? { handle: PARENT } : undefined} isModal={PARENT !== undefined} isRestorable={false}
      title={isRenamed ? "Renamed" : "Sizes"} size={isGiven ? size : undefined} minSize={form === "browse" ? { width: 600, height: 360 } : { width: 440, height: 120 }}
      onClose={() => process.exit(0)} onResizeEnd={keep}>
      <Page testID="as-page" $form={form}>
        <Buttons>
          <Button testID="as-compact" onPress={() => show("compact")} />
          <Button testID="as-error" onPress={() => show("error")} />
          <Button testID="as-browse" onPress={() => show("browse")} />
          <Button testID="as-twice" onPress={() => { show("browse"); show("error"); }} />
          <Button testID="as-same" onPress={() => setGiven({ ...size })} />
          <Button testID="as-rename" onPress={() => setIsRenamed(true)} />
          <Button testID="as-screen" onPress={() => setGiven(SCREEN)} />
          <Button testID="as-none" onPress={() => setIsGiven(false)} />
        </Buttons>
        <TextInput label="Name" testID="as-name" shouldAutoFocus onSubmit={() => {}} />
      </Page>
    </Window>
  );
};

render(<App />);
