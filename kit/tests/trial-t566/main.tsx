// T566's fixture (a trial, never lands): a list of 1,200 rows and a plain tree of 3,000 elements, each
// shown, scrolled and changed whole by a press.
import { useState, type FC } from "react";
import { List } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

const IS_TREE = process.env.T566_TREE === "yes";
const NUMBERS = Array.from({ length: IS_TREE ? 1000 : 1200 }, (_, i) => i);

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-3
  w-full
  h-full
  bg-white
`;

const Button = tiwi.view`
  h-7
  px-3
  rounded
  bg-gray-200
`;

const Rows = tiwi.scroll`
  flex-1
  min-h-0
`;

const Row = tiwi.view`
  flex
  flex-row
  h-6
  px-2
  items-center
  hover:bg-gray-100
`;

const Label = tiwi.text`
  text-xs
  text-gray-900
`;

const App: FC = () => {
  const [change, setChange] = useState(0);
  const [isShown, setIsShown] = useState(true);
  const title = (n: number) => `Row ${n}, change ${change}`;
  return (
    <Page>
      <Button testID="all" role="button" aria-label="All" onPress={() => setChange(n => n + 1)} />
      <Button testID="show" role="button" aria-label="Show" onPress={() => setIsShown(is => !is)} />
      {isShown && !IS_TREE && <List label="Rows" testID="rows" items={NUMBERS.map(n => ({ id: String(n), title: title(n), subtitle: "The footpath reaches the river" }))} rowHeight={46} />}
      {isShown && IS_TREE && (
        <Rows testID="rows-list">{NUMBERS.map(n => <Row key={n}><Label>{title(n)}</Label><Label>beside it</Label></Row>)}</Rows>
      )}
    </Page>
  );
};

render(<App />);
