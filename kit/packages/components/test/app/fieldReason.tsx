// A form of three fields whose app refuses an empty name and an address with no @ (T1900). The button
// and Return in a field try it; the first field that is refused gets the keyboard. A readout says how
// often it was tried.
import { useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, TextArea, TextInput } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  p-6
  h-full
  bg-surface-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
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
  const [errors, setErrors] = useState<{ readonly name?: string; readonly email?: string; readonly notes?: string }>({});
  const [tries, setTries] = useState(0);
  const nameBox = useRef<HostNode>(null);
  const emailBox = useRef<HostNode>(null);
  const notesBox = useRef<HostNode>(null);

  const add = () => {
    const found = {
      name: name === "" ? "Enter a name." : undefined,
      email: email.includes("@") ? undefined : "An address needs an @.",
      notes: notes === "long" ? "Shorter, please." : undefined,
    };
    setErrors(found);
    setTries(n => n + 1);
    const first = found.name ? nameBox : found.email ? emailBox : found.notes ? notesBox : undefined;
    if (first) {
      void native.focusFirst(first);
    }
  };

  return (
    <Page>
      <Column ref={nameBox}>
        <Label>Name</Label>
        <TextInput label="Name" value={name} error={errors.name} testID="name" onSubmit={add}
          onChange={next => { setName(next); setErrors(now => ({ ...now, name: undefined })); }} />
      </Column>
      <Column ref={emailBox}>
        <Label>Email</Label>
        <TextInput label="Email" value={email} error={errors.email} spelling="off" testID="email" onSubmit={add}
          onChange={next => { setEmail(next); setErrors(now => ({ ...now, email: undefined })); }} />
      </Column>
      <Column ref={notesBox}>
        <Label>Notes</Label>
        <TextArea label="Notes" value={notes} error={errors.notes} minLines={2} testID="notes"
          onChange={next => { setNotes(next); setErrors(now => ({ ...now, notes: undefined })); }} />
      </Column>
      <Button testID="add" onPress={add}>Add</Button>
      <Out role="status" aria-label={String(tries)} testID="out-tries" />
    </Page>
  );
};

render(<App />);
