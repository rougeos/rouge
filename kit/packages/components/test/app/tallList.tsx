// A React list with many rows in view (test/tallList.py; T1576): a VirtualList of 5,000 rows filling
// a window of 600 by 600, its rows low enough that TALL_ROWS of them are in view. It says on its error
// output, for each commit that rendered rows, how many rows it rendered and how many of them are new.
import { useEffect, type FC } from "react";
import { render, VirtualList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const IN_VIEW = Number(process.env.TALL_ROWS ?? 60);
const HEIGHT = 600;
const ROW_HEIGHT = HEIGHT / IN_VIEW;
const ITEMS = Array.from({ length: 5000 }, (_, i) => `Row ${i}`);

const counted = { rendered: 0, mounted: 0, isDue: false };

function count(key: "rendered" | "mounted"): void {
  counted[key]++;
  if (counted.isDue) return;
  counted.isDue = true;
  setTimeout(() => {
    console.error(`tall-rows rendered=${counted.rendered} mounted=${counted.mounted}`);
    Object.assign(counted, { rendered: 0, mounted: 0, isDue: false });
  }, 0);
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-white
`;

const Tall = tiwi(VirtualList<string>)`
  grow
  min-h-0
  w-full
`;

const Item = tiwi.view`
  flex
  items-center
  gap-3
  px-3
`;

const Line = tiwi.text`
  text-xs
`;

//
// Component.
//

const TallRow: FC<{ readonly name: string }> = props => {
  const { name } = props;
  useEffect(() => count("mounted"), []);
  return (
    <Item role="listitem" onPress={() => count("rendered")}>
      <Line>{name}</Line>
      <Line>{name.length}</Line>
    </Item>
  );
};

const renderRow = (name: string) => {
  count("rendered");
  return <TallRow name={name} />;
};

render(
  <Page>
    <Tall testID="tall-list" items={ITEMS} rowHeight={ROW_HEIGHT} renderRow={renderRow} getKey={name => name} />
  </Page>,
);
