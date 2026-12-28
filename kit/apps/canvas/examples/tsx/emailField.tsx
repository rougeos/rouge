// example:start
import { useRef, useState, type FC } from "react";
import { Button, Column, Row, TextInput } from "@rouge-kit/components";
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

const Actions = tiwi(Row)`
  justify-end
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

  // Add is never dimmed: a press says what is wrong.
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
      <Actions><Button onPress={add}>Add</Button></Actions>
    </Layout>
  );
};
// example:end
