// A field beside a list, to see what a key costs with what the window holds (T297): nothing beside the
// field, 400 rows, 1,600 rows, or 400 rows in ten groups, each inside a box of its own. A key changes the
// field alone: its text is the field's own state, and no row renders again.
import { memo, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, TextInput } from "../../src/index.ts";

//
// Constants.
//

const CASES: Readonly<Record<string, number>> = { none: 0, r400: 400, r1600: 1600, groups: 400 };
const GROUPS = 10;

//
// Props.
//

interface RowsProps {
  readonly from: number;
  readonly count: number;
}

interface BesideProps {
  readonly name: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Beside = tiwi.scroll`
  flex-1
  min-h-0
`;

const Item = tiwi(Row)`
  gap-2
  px-2
  h-6
  items-center
`;

const Dot = tiwi.view`
  size-2
  rounded-full
  bg-accent
`;

const Title = tiwi.text`
  text-xs
  text-primary
`;

const Detail = tiwi.text`
  text-xs
  text-secondary
`;

const Group = tiwi(Column)`
  rounded-lg
  border-hairline
  border-line-1
`;

//
// Component.
//

const Field: FC = () => {
  const [text, setText] = useState("");
  return <TextInput testID="field" label="Field" value={text} onChange={setText} />;
};

const Rows: FC<RowsProps> = props => {
  const { from, count } = props;
  return (
    <>
      {Array.from({ length: count }, (_, i) => (
        <Item key={i}>
          <Dot />
          <Title>{`Row ${from + i}`}</Title>
          <Detail>{`What it says, ${(from + i) * 7}`}</Detail>
        </Item>
      ))}
    </>
  );
};

const List: FC<BesideProps> = memo(function List(props) {
  const { name } = props;
  const count = CASES[name];
  if (name !== "groups") return <Beside testID={`beside-${name}`}><Rows from={0} count={count} /></Beside>;
  const each = count / GROUPS;
  return (
    <Beside testID="beside-groups">
      {Array.from({ length: GROUPS }, (_, g) => <Group key={g}><Rows from={g * each} count={each} /></Group>)}
    </Beside>
  );
});

const App: FC = () => {
  const [name, setName] = useState("none");

  return (
    <Layout>
      <Row>
        {Object.keys(CASES).map((k) => <Button key={k} testID={`do-${k}`} onPress={() => setName(k)}>{k}</Button>)}
      </Row>
      <Field />
      <List key={name} name={name} />
    </Layout>
  );
};

render(<App />);
