import { useState } from "react";
import { Column, Text, TextInput } from "@rouge-kit/components";

export function EmailField() {
  const [email, setEmail] = useState("");
  const invalid = email !== "" && !email.includes("@");
  return (
    <Column $gap="1.5" className="w-72">
      <Text $weight="medium">Email</Text>
      <TextInput label="Email" placeholder="name@example.com" value={email} onChange={setEmail} invalid={invalid} />
      {invalid ? <Text $tone="danger">An email address needs an @.</Text> : null}
    </Column>
  );
}
