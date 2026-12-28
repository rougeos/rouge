// Sections of rows (test/section.py, T1589): one whose first row is there only until a button
// takes it away, with a switch, a row with nothing to press and two rows that open; and one whose
// middle row a button marks.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Section, SectionRow, SectionRows, Switch } from "../../src/index.ts";

//
// Props.
//

interface ThreeProps {
  readonly prefix: string;
}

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

const Tile = tiwi.view`
  size-7
  bg-fill-4
`;

const Halves = tiwi(Column)`
  flex-1
  pe-2
`;

const Said = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

// Three rows from one component, as one that reads its own networks would return. All marked, so
// that their tint shows which corners are rounded.
const Three: FC<ThreeProps> = props => {
  const { prefix } = props;
  return (
    <SectionRows>
      <SectionRow label="One" isMarked testID={`${prefix}-1`} />
      <SectionRows>
        <SectionRow label="Two" isMarked testID={`${prefix}-2`} />
        <SectionRow label="Three" isMarked testID={`${prefix}-3`} />
      </SectionRows>
    </SectionRows>
  );
};

const App: FC = () => {
  const [hasFirst, setHasFirst] = useState(true);
  const [isOn, setIsOn] = useState(false);
  const [isMarked, setIsMarked] = useState(false);
  const [pressed, setPressed] = useState(0);
  return (
    <Page>
      <Section title="Network" testID="net">
        {hasFirst && <SectionRow label="Sometimes" testID="sometimes" />}
        <>
          <SectionRow label="Alpha" isLabelOfControl testID="alpha">
            <Switch label="Alpha" isChecked={isOn} onChange={setIsOn} size="small" testID="switch" />
          </SectionRow>
          <SectionRow label="Beta" value="Plain" testID="beta" />
        </>
        <SectionRow picture={<Tile testID="tile" />} label="Gamma" detail="A line" value="12 GB" testID="gamma" onPress={() => setPressed(n => n + 1)} />
        <SectionRow label="Show All" spokenLabel="Show All Apps" testID="all" onPress={() => setPressed(n => n + 1)} />
      </Section>
      <Section title="Found" testID="found">
        <SectionRow label="Before" testID="before" />
        <SectionRow label="Sought" value="Here" isMarked={isMarked} testID="sought" />
        <SectionRow label="After" testID="after" />
      </Section>
      <Row>
        <Halves>
          <Section title="Alone" testID="alone">
            <Three prefix="alone" />
          </Section>
        </Halves>
        <Halves>
          <Section title="Between" testID="between">
            <SectionRow label="Above" testID="above" />
            <Three prefix="between" />
            <SectionRow label="Below" testID="below" />
          </Section>
        </Halves>
      </Row>
      <Said testID="out-pressed" aria-label={`out-pressed=${pressed}`}>{pressed}</Said>
      <Button testID="take-first" onPress={() => setHasFirst(false)}>Take the first row away</Button>
      <Button testID="mark" onPress={() => setIsMarked(true)}>Mark</Button>
    </Page>
  );
};

render(<App />);
