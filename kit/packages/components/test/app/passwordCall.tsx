// A call that takes passwords (test/password_call.py, D248): the three fields of a page that changes a
// password, an ordinary field, and each call's end as the app has it. Return calls only when the two are the
// same, as a page does; `Change` does not look. `Slow`: the app's code works for a moment before it calls.
// `Alone`: nothing repeats the new password. `Twice`: a second field for the current one, a page's mistake, and
// `Again`: one for the repeated one. Its fields stay on while a call runs, which a page's do not: what is typed
// then is what this looks at.
import { useRef, useState, type FC } from "react";
import { render, usePassword, type Password } from "@rouge-kit/react";
import { passwordCalls } from "@rouge-kit/react/password-call";
import { tiwi } from "@rouge-kit/style";
import { accountsService, callService } from "@rouge-kit/system";
import { Button, Column, PasswordInput, Row, TextInput } from "../../src/index.ts";

//
// Constants.
//

const SERVICE = { interface: "com.rougeos.Accounts", socket: { path: "/nowhere" } };
const REVISION = 7;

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

/** A call that the service's file does not have so. */
const mistaken = (method: string, parameters: object) =>
  callService({ service: SERVICE, method, passwords: passwordCalls, read: answer => answer }, parameters);

const App: FC = () => {
  const [isOpen, setIsOpen] = useState(true);
  const [isSlow, setIsSlow] = useState(false);
  const [isAlone, setIsAlone] = useState(false);
  const [isTwice, setIsTwice] = useState(false);
  const [isAgainTwice, setIsAgainTwice] = useState(false);
  const [plain, setPlain] = useState("");
  const [isAsking, setIsAsking] = useState(false);
  const [ends, setEnds] = useState<readonly string[]>([]);
  const [took, setTook] = useState(0);
  const [later, setLater] = useState(0);
  const current = usePassword();
  const next = usePassword();
  const again = usePassword({ repeats: next });
  const stopRef = useRef<AbortController>(undefined);

  const ask = async (call: (signal: AbortSignal) => Promise<object>) => {
    stopRef.current = new AbortController();
    setIsAsking(true);
    const from = performance.now();
    const end = await call(stopRef.current.signal).then(JSON.stringify, (error: Error) => `mistake: ${error.message}`);
    setTook(Math.round(performance.now() - from));
    setIsAsking(false);
    setEnds(before => [...before, end]);
  };
  const change = () => ask(signal => accountsService.setPassword({ revision: REVISION, password: current, newPassword: next }, { signal }));

  const submit = () => {
    if (!again.isSame) {
      return;
    }
    // Under the second after which the window is drawn busy.
    const until = performance.now() + (isSlow ? 800 : 0);
    while (performance.now() < until);
    void change();
    // The app draws something else once it has answered Return: the letter waits for the call all the same.
    setTimeout(() => setLater(before => before + 1), 10);
  };

  return (
    <Page>
      <TextInput testID="plain" label="Plain" spelling="off" value={plain} onChange={setPlain} />
      {isOpen ? (
        <>
          <PasswordInput testID="current" label="Current" password={current} />
          <PasswordInput testID="next" label="New" password={next} />
          {isAlone ? undefined : <PasswordInput testID="again" label="Again" password={again} onSubmit={submit} />}
          {isTwice ? <PasswordInput testID="twice" label="Twice" password={current} /> : undefined}
          {isAgainTwice ? <PasswordInput testID="again-twice" label="Again Twice" password={again} /> : undefined}
        </>
      ) : undefined}
      <Row>
        <Button testID="do-change" onPress={change}>Change</Button>
        <Button testID="do-remove" onPress={() => ask(signal => accountsService.removeOwn({ revision: REVISION, password: current }, { signal }))}>Remove</Button>
        <Button testID="do-stop" onPress={() => stopRef.current?.abort()}>Stop</Button>
        <Button testID="do-open" onPress={() => setIsOpen(before => !before)}>Open</Button>
        <Button testID="do-slow" onPress={() => setIsSlow(before => !before)}>Slow</Button>
        <Button testID="do-alone" onPress={() => setIsAlone(before => !before)}>Alone</Button>
        <Button testID="do-twice" onPress={() => setIsTwice(before => !before)}>Twice</Button>
        <Button testID="do-again-twice" onPress={() => setIsAgainTwice(before => !before)}>Again</Button>
        <Button testID="do-give-a-text" onPress={() => ask(() => mistaken("SetPassword", { revision: REVISION, password: plain, new_password: next }))}>Text</Button>
        <Button testID="do-call-another" onPress={() => ask(() => mistaken("Change", { revision: REVISION, display_name: current }))}>Another</Button>
      </Row>
      <Out id="open" value={isOpen ? "yes" : "no"} />
      <Out id="slow" value={isSlow ? "yes" : "no"} />
      <Out id="alone" value={isAlone ? "yes" : "no"} />
      <Out id="twice" value={isTwice ? "yes" : "no"} />
      <Out id="again-twice" value={isAgainTwice ? "yes" : "no"} />
      <Out id="plain" value={`${plain.length}`} />
      <Out id="fields" value={[current, next, again].map(said).join(", ")} />
      <Out id="asking" value={isAsking ? "yes" : "no"} />
      <Out id="ends" value={`${ends.length}`} />
      <Out id="end" value={ends.at(-1) ?? "none"} />
      <Out id="took" value={`${took}`} />
      <Out id="later" value={`${later}`} />
    </Page>
  );
};

render(<App />);
