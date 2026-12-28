// A form whose app refuses an empty name, an address with no @, a wrong password and a long note
// (T1900). The button and Return in a field try it, and the first field that is refused gets the
// keyboard. The password's field has no test id, as an app's may not. "Clear Reasons" takes the reasons
// away while a field has the keyboard, as an app does that looks again by itself; "Refuse Email" gives
// one then.
import { useRef, useState, type FC, type RefObject } from "react";
import { native, render, usePassword, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, PasswordInput, Row, TextArea, TextInput } from "../../src/index.ts";

type FieldName = "name" | "email" | "password" | "notes";

//
// Style.
//

// Room for a reason between two fields, so that the check reads each by itself.
const Page = tiwi(Column)`
  gap-10
  p-6
  h-full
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
  const [name, setName] = useState("");
  const [email, setEmail] = useState("ada");
  const [notes, setNotes] = useState("long");
  const [errors, setErrors] = useState<{ readonly [field in FieldName]?: string }>({});
  const [tries, setTries] = useState(0);
  const password = usePassword();
  const boxes: Record<FieldName, RefObject<HostNode | null>> = { name: useRef(null), email: useRef(null), password: useRef(null), notes: useRef(null) };

  const take = (field: FieldName) => setErrors(now => ({ ...now, [field]: undefined }));

  const add = () => {
    const found = {
      name: name === "" ? "Enter a name." : undefined,
      email: email.includes("@") ? undefined : "An address needs an @.",
      password: password.isEmpty ? "Enter the password." : undefined,
      notes: notes === "long" ? "Shorter, please." : undefined,
    };
    setErrors(found);
    setTries(n => n + 1);
    const first = (["name", "email", "password", "notes"] as const).find(field => found[field]);
    if (first) {
      void native.focusFirst(boxes[first]);
    }
  };

  return (
    <Page>
      <Column ref={boxes.name}>
        <TextInput label="Name" value={name} error={errors.name} testID="name" onSubmit={add} onChange={next => { setName(next); take("name"); }} />
      </Column>
      <Column ref={boxes.email}>
        <TextInput label="Email" value={email} error={errors.email} spelling="off" testID="email" onSubmit={add} onChange={next => { setEmail(next); take("email"); }} />
      </Column>
      <Column ref={boxes.password}>
        <PasswordInput label="Password" password={password} error={password.isEmpty ? errors.password : undefined} onSubmit={add} />
      </Column>
      <Column ref={boxes.notes}>
        <TextArea label="Notes" value={notes} error={errors.notes} minLines={2} testID="notes" onChange={next => { setNotes(next); take("notes"); }} />
      </Column>
      <Buttons>
        <Button testID="add" onPress={add}>Add</Button>
        <Button testID="do-clear" onPress={() => setErrors({})}>Clear Reasons</Button>
        <Button testID="do-refuse" onPress={() => setErrors({ email: "An address needs an @." })}>Refuse Email</Button>
      </Buttons>
      <Out role="status" aria-label={`out-tries=${tries}`} testID="out-tries" />
      <Out role="status" aria-label={`out-name=${name}`} testID="out-name" />
      <Out role="status" aria-label={`out-email=${email}`} testID="out-email" />
    </Page>
  );
};

render(<App />);
