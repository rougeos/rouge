// A window whose list of generated rows comes in one of four ways, for the check of the record of which
// presented frame first showed which rows (test/first_rows.py, KIT_FIRST_ROWS; T1441). The app keeps
// running without its window (`kit.runsWithoutWindow`), so that a launch opens it again; "Close" closes
// it, and each press of "Again" changes its own words and nothing else, so that a frame is drawn. Every
// opening starts over.
//
// FIRST_ROWS_MODE:
//   right    the rows from the first render on
//   empty    no rows first, then the rows
//   old      an earlier listing first, then the rows
//   hidden   the rows from the first render on, drawn with no opacity at first
// The change comes LATER_MS after the window's first render.
import { useEffect, useState, type FC } from "react";
import { Button, Table, type TableColumn } from "@rouge-kit/components";
import { isWindowlessStart, onLaunch, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const MODE = process.env.FIRST_ROWS_MODE ?? "right";
const LATER_MS = 250;
// Far more than the window holds, so that the list has rows out of view.
const COUNT = 200;

interface Entry {
  readonly name: string;
}

const listing = (prefix: string) => Array.from({ length: COUNT }, (_, i): Entry => ({ name: `${prefix}-${String(i).padStart(3, "0")}` }));
const ROWS = listing("new");
const OLD_ROWS = listing("old");
const COLUMNS: readonly TableColumn<Entry>[] = [{ id: "name", title: "Name", value: entry => entry.name }];
const nameOf = (entry: Entry) => entry.name;

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-white
`;

const Area = tiwi.view`
  w-full
  flex-1
  min-h-0
  ${{ hidden: "opacity-0" }}
`;

//
// Component.
//

const Listing: FC = () => {
  const [isLater, setLater] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => setLater(true), LATER_MS);
    return () => clearTimeout(timer);
  }, []);

  const rows = isLater || MODE === "right" || MODE === "hidden" ? ROWS : MODE === "old" ? OLD_ROWS : [];

  return (
    <Area $hidden={MODE === "hidden" && !isLater}>
      <Table label="Entries" rows={rows} rowKey={nameOf} columns={COLUMNS} testID="rows" />
    </Area>
  );
};

const App: FC = () => {
  const [isOpen, setOpen] = useState(!isWindowlessStart());
  const [presses, setPresses] = useState(0);

  useEffect(() => onLaunch(() => setOpen(true)), []);

  return isOpen ? (
    <Window onClose={() => setOpen(false)}>
      <Page>
        <Button testID="close" onPress={() => setOpen(false)}>
          Close
        </Button>
        <Button testID="again" onPress={() => setPresses(before => before + 1)}>
          {`Again ${presses}`}
        </Button>
        <Listing />
      </Page>
    </Window>
  ) : null;
};

render(<App />);
