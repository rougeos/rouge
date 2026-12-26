// TRIAL ONLY (T1594), never landed: one field that says what is in it.
import { render, Window } from "@rouge-kit/react";
import { TextInput } from "@rouge-kit/components";

const hex = (text: string) => Buffer.from(text, "utf8").toString("hex");

render(
  <Window initialSize={{ width: 400, height: 300 }} onClose={() => process.exit(0)}>
    <TextInput label="typed" spelling="off" shouldAutoFocus onChange={(text) => console.log(`text ${hex(text)}`)} />
  </Window>,
);
