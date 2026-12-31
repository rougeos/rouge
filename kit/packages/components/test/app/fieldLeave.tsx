// What a field tells as the person leaves it (`onLeave`, test/field_leave.py, T2973): setup's rows, a
// password, its short confirmation judged as it is left, and a second row under it. Each call is kept in
// `out-left` with what it was given, and written to standard error, where it can be read once the window
// is gone.
import { useContext, useEffect, useState, type FC } from "react";
import { addWindowSignalListener, render, SurfaceContext, usePassword } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, PasswordInput, Row, Section, SectionRow, TextInput } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
  p-4
  size-full
  bg-surface-1
`;

const Buttons = tiwi(Row)`
  gap-2
`;

const Out = tiwi.view`
  absolute
  w-px
  h-px
`;

//
// Component.
//

const App: FC = () => {
  const first = usePassword();
  const [repeat, setRepeat] = useState("");
  const [computer, setComputer] = useState("");
  const [left, setLeft] = useState("");
  const [returns, setReturns] = useState(0);
  const [error, setError] = useState<string>();
  const [isDisabled, setIsDisabled] = useState(false);
  const [isRemoved, setIsRemoved] = useState(false);
  const [window, setWindow] = useState("");
  const surface = useContext(SurfaceContext);

  useEffect(() => surface && addWindowSignalListener(({ kind }) => { if (kind !== "shown") { setWindow(now => `${now}${kind} `); } }, surface), [surface]);

  // Takes whatever the call gives it, so that the check sees if that is ever something.
  const note = (name: string) => (...given: unknown[]) => {
    const call = `${name}${JSON.stringify(given)}`;
    console.error(`LEFT ${call}`);
    setLeft(now => `${now}${call} `);
  };
  const submit = () => setReturns(n => n + 1);

  return (
    <Page>
      <Section>
        <SectionRow label="Password" isLabelOfControl>
          <PasswordInput variant="row" label="Password" password={first} testID="first" onSubmit={submit} onLeave={note("first")} />
        </SectionRow>
        {isRemoved ? undefined : (
          <SectionRow label="Confirm password" isLabelOfControl>
            <TextInput variant="row" label="Confirm password" isSecure testID="repeat" value={repeat} error={error} isDisabled={isDisabled}
              onChange={next => { setRepeat(next); setError(undefined); }} onSubmit={submit}
              onLeave={(...given: unknown[]) => {
                note("repeat")(...given);
                setError(repeat.length < 12 ? "The passwords do not match." : undefined);
              }} />
          </SectionRow>
        )}
        <SectionRow label="Computer name" isLabelOfControl>
          <TextInput variant="row" label="Computer name" testID="computer" value={computer} spelling="off" onChange={setComputer} />
        </SectionRow>
      </Section>
      <Buttons>
        <Button testID="do-disable" onPress={() => setIsDisabled(true)}>Disable</Button>
        <Button testID="do-enable" onPress={() => setIsDisabled(false)}>Enable</Button>
        <Button testID="do-remove" onPress={() => setIsRemoved(true)}>Remove</Button>
      </Buttons>
      <Out role="status" aria-label={`out-left=${left}`} testID="out-left" />
      <Out role="status" aria-label={`out-returns=${returns}`} testID="out-returns" />
      <Out role="status" aria-label={`out-refused=${error !== undefined}`} testID="out-refused" />
      <Out role="status" aria-label={`out-window=${window}`} testID="out-window" />
    </Page>
  );
};

render(<App />);
