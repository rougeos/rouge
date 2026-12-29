// The password field (test/password.py, D248): two that belong together, the first an element that asks
// for every key, the second a `PasswordInput`; a third that asks for no key and shows the text it is
// submitted with; an ordinary field that asks for every key; and all that the app hears of them, by where
// it heard it: at the field, at the page around it, and in the window.
import { useEffect, useState, type FC } from "react";
import { addKeyListener, render, usePassword, type KeyDownEvent, type Password } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, PasswordInput, Row } from "../../src/index.ts";

//
// Constants.
//

const KEYS = ["*", "Backspace", "Delete", "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown", "Enter", "Escape"];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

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

const Field = tiwi.input`
  w-80
  h-7
  px-2
  border
  border-line-0
  text-primary-solid
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

const said = (password: Password) => `${password.isEmpty ? "empty" : "filled"}${password.isSame ? " same" : ""}`;

const App: FC = () => {
  const [isOpen, setIsOpen] = useState(true);
  const [isDisabled, setIsDisabled] = useState(false);
  const [isRevealed, setIsRevealed] = useState(false);
  const [plain, setPlain] = useState("");
  const [heard, setHeard] = useState<readonly string[]>([]);
  const [expired, setExpired] = useState<readonly string[]>([]);
  const first = usePassword({ onExpire: () => setExpired(before => [...before, second.isSame ? "same" : "other"]) });
  const second = usePassword({ repeats: first });
  const third = usePassword();

  const hear = (where: string, what: string) => setHeard(before => [...before, `${where}:${what}`]);
  const hearAt = (where: string) => (e: KeyDownEvent) => hear(where, e.key);
  useEffect(() => addKeyListener(e => hear("window", e.key)), []);

  return (
    <Page keys={KEYS} onKeyDown={hearAt("page")}>
      {isOpen ? (
        <>
          <Field testID="plain" role="textbox" aria-label="Plain" spelling="off" value={plain} keys={["Escape"]} onChangeText={setPlain} />
          <Field testID="asks" role="textbox" aria-label="Asks" spelling="off" keys={KEYS} onKeyDown={hearAt("asks")} />
          <Field
            testID="first" role="textbox" aria-label="First" password={first} revealed={isRevealed} disabled={isDisabled}
            keys={KEYS} onKeyDown={hearAt("first")}
            onChangeText={text => hear("text", text)} onSubmit={text => hear("submit", text)}
          />
          <PasswordInput testID="second" label="Second" password={second} isRevealed={isRevealed} onSubmit={() => hear("second", "submit")} />
          <Field testID="third" role="textbox" aria-label="Third" password={third} disabled={isDisabled} onSubmit={text => hear("third", `submit(${text})`)} />
        </>
      ) : undefined}
      <Row>
        <Button testID="do-close" onPress={() => setIsOpen(false)}>Close</Button>
        <Button testID="do-disable" onPress={() => setIsDisabled(before => !before)}>Disable</Button>
        <Button testID="do-clear" onPress={() => [first, second, third].forEach(password => password.clear())}>Clear</Button>
        <Button testID="do-reveal" onPress={() => setIsRevealed(before => !before)}>Reveal</Button>
        <Button testID="do-focus" onPress={() => first.focus()}>Focus</Button>
        <Button testID="do-forget" onPress={() => setHeard([])}>Forget</Button>
        <Button testID="do-fill-hangul" onPress={() => setPlain("비밀번호열쇠")}>Hangul</Button>
        <Button testID="do-fill-1023" onPress={() => setPlain("k".repeat(1023))}>1,023</Button>
        <Button testID="do-fill-1025" onPress={() => setPlain("k".repeat(1025))}>1,025</Button>
      </Row>
      <Out id="open" value={isOpen ? "yes" : "no"} />
      <Out id="revealed" value={isRevealed ? "yes" : "no"} />
      <Out id="disabled" value={isDisabled ? "yes" : "no"} />
      <Out id="first" value={said(first)} />
      <Out id="second" value={said(second)} />
      <Out id="third" value={said(third)} />
      <Out id="expired" value={expired.join(" ") || "nothing"} />
      <Out id="plain" value={`${plain.length}`} />
      <Out id="heard" value={heard.join(" ") || "nothing"} />
    </Page>
  );
};

render(<App />);
