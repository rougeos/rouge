// Three tables of file names too long for their column, for what the middle cut costs while they
// scroll (tests/bench/truncate_fade.py --cut middle; T861): tm-middle has 10,000 rows cut in the
// middle, tm-end the same rows cut at the end, tm-few 200 rows cut in the middle.
import type { FC } from "react";
import { Table, type TableColumn } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

interface Entry {
  readonly name: string;
}

const ROWS: readonly Entry[] = Array.from({ length: 10_000 }, (_, i) => ({ name: `North coast survey 2026, sheet ${i + 1} rev ${(i % 9) + 1}.pdf` }));
const FEW = ROWS.slice(0, 200);
const MIDDLE: readonly TableColumn<Entry>[] = [{ id: "name", title: "Name", value: entry => entry.name, cut: "middle" }];
const END: readonly TableColumn<Entry>[] = [{ id: "name", title: "Name", value: entry => entry.name }];
const rowKey = (entry: Entry) => entry.name;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Sized = tiwi.view`
  flex
  w-[220px]
  h-[600px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => {
  return (
    <Page>
      <Sized><Table label={t`Files`} rows={ROWS} rowKey={rowKey} columns={MIDDLE} testID="tm-middle" /></Sized>
      <Sized><Table label={t`Files`} rows={ROWS} rowKey={rowKey} columns={END} testID="tm-end" /></Sized>
      <Sized><Table label={t`Files`} rows={FEW} rowKey={rowKey} columns={MIDDLE} testID="tm-few" /></Sized>
    </Page>
  );
};

render(<App />);
