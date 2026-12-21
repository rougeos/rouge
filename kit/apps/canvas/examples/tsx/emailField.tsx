// example:start
import { useState, type FC } from "react";
import { Column, TextInput } from "@rouge-kit/components";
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

const Problem = tiwi.text`
  text-xs
  text-danger
`;

//
// Component.
//

export const EmailField: FC = () => {
  const [email, setEmail] = useState("");
  const isInvalid = email !== "" && !email.includes("@");

  return (
    <Layout>
      <Label>Email</Label>
      <TextInput label="Email" placeholder="name@example.com" value={email} isInvalid={isInvalid} spelling="off" onChange={setEmail} />
      {isInvalid ? <Problem>An email address needs an @.</Problem> : undefined}
    </Layout>
  );
};
// example:end
