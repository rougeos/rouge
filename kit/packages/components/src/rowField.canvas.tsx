// A value typed in a settings row (`TextInput variant="row"`, T2787). All names are made up.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { usePassword } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { PasswordInput } from "./passwordInput.tsx";
import { Preview } from "./preview.tsx";
import { Section } from "./section.tsx";
import { SectionRow } from "./sectionRow.tsx";
import { Switch } from "./switch.tsx";
import { TextInput } from "./textInput.tsx";

//
// Constants.
//

const LONG = "Augusta Ada King, Countess of Lovelace, born Byron in London";

//
// Style.
//

const Page = tiwi(Column)`
  w-[420px]
  gap-4
`;

//
// Component.
//

const PasswordRow: FC = () => {
  const password = usePassword();
  return (
    <SectionRow label="Password" isLabelOfControl><PasswordInput variant="row" label="Password" password={password} placeholder="Required" /></SectionRow>
  );
};

export const InRow = entry("Text field: in a settings row", () => (
  <Preview>
    <Page>
      <Section title="Empty, filled and disabled">
        <SectionRow label="Full name" isLabelOfControl><TextInput variant="row" label="Full name" placeholder="Ada Lovelace" /></SectionRow>
        <SectionRow label="Account name" isLabelOfControl><TextInput variant="row" label="Account name" placeholder="ada" spelling="off" defaultValue="ada" /></SectionRow>
        <SectionRow label="Computer name" isLabelOfControl isDisabled><TextInput variant="row" label="Computer name" defaultValue="Study desk" isDisabled /></SectionRow>
        <PasswordRow />
        <SectionRow label="Log in automatically" isLabelOfControl><Switch label="Log in automatically" size="small" /></SectionRow>
        <SectionRow label="Region" value="North" />
      </Section>
      <Section title="Focused, long and refused">
        <SectionRow label="Focused" isLabelOfControl><TextInput variant="row" label="Focused" defaultValue="Ada Lovelace" shouldAutoFocus /></SectionRow>
        <SectionRow label="Focused, empty" isLabelOfControl><TextInput variant="row" label="Focused, empty" placeholder="Required" forceState={["focus"]} /></SectionRow>
        <SectionRow label="Long name" isLabelOfControl><TextInput variant="row" label="Long name" defaultValue={LONG} /></SectionRow>
        <SectionRow label="A much longer label that needs two lines of the row" isLabelOfControl><TextInput variant="row" label="Long label" defaultValue={LONG} /></SectionRow>
        <SectionRow label="Taken" detail="Used to sign in" isLabelOfControl><TextInput variant="row" label="Taken" defaultValue="root" error="This name is taken." spelling="off" /></SectionRow>
      </Section>
    </Page>
  </Preview>
), { group: "Components/Text field", size: "content" });
