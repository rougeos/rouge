// example:start
import { useRef, useState, type FC } from "react";
import { Button, Column, TextInput } from "@rouge-kit/components";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1.5
  w-72
`;

const Label = tiwi.text`
  text-xs
  font-medium
  text-primary
`;

//
// Component.
//

export const EmailField: FC = () => {
  const [email, setEmail] = useState("");
  const [error, setError] = useState<string>();
  const form = useRef<HostNode>(null);

  const change = (next: string) => {
    setEmail(next);
    setError(undefined);
  };

  // The button is never dimmed for a wrong value: a press says what is wrong, at its field.
  const add = () => {
    if (!email.includes("@")) {
      setError("An address needs an @.");
      void native.focusFirst(form);
    }
  };

  return (
    <Layout ref={form}>
      <Label>Email</Label>
      <TextInput label="Email" placeholder="name@example.com" value={email} error={error} spelling="off" onChange={change} onSubmit={add} />
      <Button onPress={add}>Add</Button>
    </Layout>
  );
};
// example:end
