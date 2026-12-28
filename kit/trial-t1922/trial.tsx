// A trial, never lands (T1922): two fields that say what is in them.
import { render, Window } from "@rouge-kit/react";
import { Column, TextArea, TextInput } from "@rouge-kit/components";

const say = (what: string) => (text: string) => console.log(`${what} ${Buffer.from(text, "utf8").toString("hex")}`);

render(
  <Window initialSize={{ width: 500, height: 300 }} onClose={() => process.exit(0)}>
    <Column>
      <TextArea label="field" spelling="off" shouldAutoFocus onChange={say("text")} onCancel={() => say("key")("Escape")} />
      <TextInput label="secret" isSecure onChange={say("password")} />
    </Column>
  </Window>,
);
