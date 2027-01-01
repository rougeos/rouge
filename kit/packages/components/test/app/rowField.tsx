// Fields whose line is longer than their room (test/row_field.py, T2791): a settings row's password
// and long value, which end at the right, and a field aligned at its start.
import type { FC } from "react";
import { render, usePassword } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PasswordInput, Section, SectionRow, TextInput } from "../../src/index.ts";

//
// Constants.
//

/** A solid block first, so that a picture shows whether the line's start is drawn. */
const LONG = "\u2588\u2588 Augusta Ada King, Countess of Lovelace, born Byron in London, who wrote of the engine";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-4
  p-4
  size-full
  bg-surface-1
`;

const Plain = tiwi.view`
  w-[300px]
`;

//
// Component.
//

const App: FC = () => {
  const password = usePassword();

  return (
    <Page>
      <Section>
        <SectionRow label="Password" isLabelOfControl>
          <PasswordInput variant="row" label="Password" password={password} testID="secret" />
        </SectionRow>
        <SectionRow label="Name" isLabelOfControl>
          <TextInput variant="row" label="Name" testID="name" defaultValue={LONG} spelling="off" />
        </SectionRow>
        <SectionRow label="Short" isLabelOfControl>
          <TextInput variant="row" label="Short" testID="short" defaultValue="Ada" spelling="off" />
        </SectionRow>
      </Section>
      <Plain>
        <TextInput label="Plain" testID="plain" defaultValue={LONG} spelling="off" />
      </Plain>
    </Page>
  );
};

render(<App />);
