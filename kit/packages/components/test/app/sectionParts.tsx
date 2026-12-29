// What a Section holds besides plain rows (test/section.py, T1630): parts that are no rows in each
// place, a row that acts beside one that opens, and rows that say how something stands.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Section, SectionPart, SectionRow, Switch } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  p-4
  gap-4
  bg-surface-1
`;

const Inside = tiwi.view`
  w-full
  h-10
  bg-fill-4
`;

const Said = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const [percent, setPercent] = useState(40);
  const [state, setState] = useState("Downloading");
  const [done, setDone] = useState("Checking");
  const [acted, setActed] = useState(0);
  const [saving, setSaving] = useState<string>();
  const [note, setNote] = useState<string>();
  return (
    <Page>
      <Section title="Parts" testID="parts">
        <SectionPart isMarked testID="first"><Inside testID="first-inside" /></SectionPart>
        <SectionPart isMarked testID="middle"><Inside testID="middle-inside" /></SectionPart>
        <SectionPart isMarked testID="last"><Inside testID="last-inside" /></SectionPart>
      </Section>
      <Section title="One" testID="one">
        <SectionPart isMarked testID="only"><Inside testID="only-inside" /></SectionPart>
      </Section>
      <Section title="Rows" note={note} isStatus testID="rows">
        <SectionRow label="Join Harbor" value="Saved" isAction testID="acts" onPress={() => setActed(n => n + 1)} />
        <SectionRow label="Other Networks" value="Saved" testID="opens" onPress={() => {}} />
        <SectionRow label="System Update" detail={state} value={`${percent}%`} isStatus testID="update" />
        <SectionRow label={done} isStatus testID="check" />
        <SectionRow label="Update by Itself" detail={saving} isLabelOfControl isStatus testID="auto">
          <Switch label="Update by Itself" size="small" testID="auto-switch" />
        </SectionRow>
      </Section>
      <Said testID="out-acted" aria-label={`out-acted=${acted}`}>{acted}</Said>
      <Row>
        <Button testID="step" onPress={() => setPercent(n => n + 7)}>Step</Button>
        <Button testID="state" onPress={() => setState("Installing")}>Go On</Button>
        <Button testID="save" onPress={() => setSaving("Saving…")}>Save</Button>
        <Button testID="saved" onPress={() => setSaving(undefined)}>Saved</Button>
        <Button testID="send" onPress={() => setNote("Changing output…")}>Change</Button>
        <Button testID="refuse" onPress={() => setNote("It could not be applied.")}>Refuse</Button>
        <Button testID="clear" onPress={() => setNote(undefined)}>Clear</Button>
        <Button testID="done" onPress={() => setDone("Up to date")}>Finish</Button>
      </Row>
    </Page>
  );
};

render(<App />);
