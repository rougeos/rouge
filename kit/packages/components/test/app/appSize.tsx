// A window whose app gives its size (test/app_size.py, T2309; `<Window size>`). One form is one
// color, edge to edge, and both change in one commit, so that a frame with one form's color at
// another's size is seen for what it is. It is the app's only window.
//
// ROWS: compact and error instead take the sizes of one and two transfers in Files (T2779).
// PARENT: the handle of the window it belongs to, or nothing. APP_OUT: a line for each thing it hears.
// FORM: the form it opens in, `compact` without it; `nofit` asks for a content's height with no `<WindowFit>`.
//
// `fit` and `more` give `height: "content"`: a bar of 30 around the content, and in the content's
// `<WindowFit>` 172 of fixed heights, with 40 more in `more`. So their windows are 202 and 242 high.
import { appendFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render, Window, type ContentHeightSize, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextInput, WindowFit } from "../../src/index.ts";

//
// Constants.
//

const PARENT = process.env.PARENT || undefined;
const OUT = process.env.APP_OUT ?? "";
const showsRows = process.env.ROWS === "1";
const COMPACT: WindowSize = showsRows ? { width: 428, height: 108 } : { width: 440, height: 175 };
const WITH_ERROR: WindowSize = showsRows ? { width: 428, height: 182 } : { width: 440, height: 197 };
const BROWSE: WindowSize = { width: 680, height: 480 };
const SCREEN: WindowSize = { width: 9000, height: 9000 };
const BY_CONTENT: ContentHeightSize = { width: 440, height: "content" };

const say = (...line: unknown[]) => appendFileSync(OUT, JSON.stringify(line) + "\n");

type Form = "compact" | "error" | "browse" | "fit" | "more" | "nofit";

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
      fit: "bg-[#802080]",
      more: "bg-[#c08020]",
      nofit: "bg-[#606060]",
    },
  }}
`;

// What the window draws around its content.
const Bar = tiwi.view`
  shrink-0

  ${{
    fit: "h-[30px]",
  }}
`;

const Area = tiwi.view`
  flex
  flex-col
  flex-1
  min-h-0
`;

const Buttons = tiwi.view`
  flex
  flex-row
  gap-1
  h-[32px]
  shrink-0
`;

const NameBox = tiwi.view`
  w-[100px]
  h-[40px]
  shrink-0
`;

const Block = tiwi.view`
  shrink-0

  ${{
    part: {
      body: "h-[100px]",
      line: "h-[40px]",
    },
  }}
`;

const Button = tiwi.view`
  w-[24px]
  h-[20px]
`;

//
// Component.
//

const App: FC = () => {
  const [form, setForm] = useState<Form>((process.env.FORM as Form | undefined) ?? "compact");
  const [browse, setBrowse] = useState(BROWSE);
  const [given, setGiven] = useState<WindowSize | ContentHeightSize | undefined>(undefined);
  const [isGiven, setIsGiven] = useState(true);
  const [isRenamed, setIsRenamed] = useState(false);

  useEffect(() => say("mounted"), []);

  const isFit = form === "fit" || form === "more" || form === "nofit";
  const size: WindowSize | ContentHeightSize = given ?? { compact: COMPACT, error: WITH_ERROR, browse, fit: BY_CONTENT, more: BY_CONTENT, nofit: BY_CONTENT }[form];
  const minSize = showsRows ? { width: 428, height: form === "compact" ? 108 : 110 }
    : form === "browse" ? { width: 600, height: 360 } : { width: 440, height: 120 };
  const show = (next: Form) => {
    setForm(next);
    setGiven(undefined);
    setIsGiven(true);
  };
  const keep = (next: WindowSize) => {
    say("told", next.width, next.height);
    if (form === "browse") setBrowse(next);
  };

  const content = (
    <>
      <Buttons>
        <Button testID="as-compact" onPress={() => show("compact")} />
        <Button testID="as-error" onPress={() => show("error")} />
        <Button testID="as-browse" onPress={() => show("browse")} />
        <Button testID="as-twice" onPress={() => { show("browse"); show("error"); }} />
        <Button testID="as-same" onPress={() => setGiven({ ...size })} />
        <Button testID="as-rename" onPress={() => setIsRenamed(true)} />
        <Button testID="as-screen" onPress={() => setGiven(SCREEN)} />
        <Button testID="as-fit" onPress={() => show("fit")} />
        <Button testID="as-more" onPress={() => show("more")} />
        <Button testID="as-nofit" onPress={() => show("nofit")} />
        <Button testID="as-none" onPress={() => setIsGiven(false)} />
      </Buttons>
      <NameBox>
        <TextInput label="Name" testID="as-name" shouldAutoFocus onSubmit={() => {}} />
      </NameBox>
      <Block $part="body" />
      {form === "more" ? <Block $part="line" /> : undefined}
    </>
  );

  return (
    <Window parent={PARENT ? { handle: PARENT } : undefined} isModal={PARENT !== undefined} isRestorable={false}
      title={isRenamed ? "Renamed" : "Sizes"} size={isGiven ? size : undefined} shouldAnimateResize={showsRows} minSize={minSize}
      onClose={() => process.exit(0)} onResizeEnd={keep}>
      <Page testID="as-page" $form={form}>
        <Bar $fit={isFit} />
        <Area>
          {form === "nofit" ? (
            <Area>{content}</Area>
          ) : (
            <WindowFit>{content}</WindowFit>
          )}
        </Area>
      </Page>
    </Window>
  );
};

render(<App />);
