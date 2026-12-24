// Where one line of text stands (test/text_edge.py; T1363): names in Hebrew and Arabic begin at
// the left, beside what is before them, as the interface reads; their letters run as before.
//   te-NAME        a name in a box 300 pt wide (CASES), and te-latin, what they stand beside.
//   te-cut-KIND-X  a long Hebrew name cut in a box 150 pt wide: X is a name, the same with another
//                  end, or with another start.
//   te-wrap, te-lines, te-field  what stays at the right: wrapped text, two lines, a field.
//   te-table, te-list  the same names in a table's column and in a list.
//   te-read, te-into   a name that can be selected, and a field to paste it into.
import type { FC } from "react";
import { List, Table, TextInput, type TableColumn } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

const NAMES = {
  latin: "Yearly report",
  hebrew: "דוח שנתי",
  arabic: "تقرير سنوي",
  mixed: "דוח 2026 (ב).pdf",
} as const;
const ROWS = Object.entries(NAMES).map(([id, name]) => ({ id, name }));
const LONG = "סקר החוף הצפוני לשנת אלפיים ועשרים ושש";
const CUTS = { one: `${LONG} גרסה ראשונה`, end: `${LONG} טיוטה אחרת לגמרי`, start: `מפת ${LONG} גרסה ראשונה` } as const;
const COLUMNS: readonly TableColumn<(typeof ROWS)[number]>[] = [
  // Resizable: the cells of such a column have an id each, which the check reads them by.
  { id: "name", title: "Name", width: 280, isResizable: true, value: row => row.name },
];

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

const Column = tiwi.view`
  flex
  flex-col
  gap-1
  shrink-0
`;

const Box = tiwi.view`
  flex
  flex-col
  w-[300px]
  py-1
  shrink-0
`;

const CutBox = tiwi.view`
  flex
  flex-col
  w-[150px]
  py-1
  shrink-0
`;

const Name = tiwi.text`
  text-sm
  text-primary
  truncate
`;

const End = tiwi(Name)`
  text-right
`;

const Center = tiwi(Name)`
  text-center
`;

const Fade = tiwi.text`
  text-sm
  text-primary
  truncate-fade
`;

const Middle = tiwi.text`
  text-sm
  text-primary
  truncate-middle
`;

const Wrapped = tiwi.text`
  text-sm
  text-primary
  whitespace-normal
`;

const Lines = tiwi.text`
  text-sm
  text-primary
`;

// Room of its own at both ends, so that a drag begins and ends on the text beside its letters.
const Read = tiwi(Name)`
  select-text
  px-4
`;

const Sized = tiwi.view`
  flex
  w-[300px]
  h-[160px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => {
  return (
    <Page>
      <Column>
        {ROWS.map(row => (
          <Box key={row.id} testID={`te-${row.id}`}><Name>{row.name}</Name></Box>
        ))}
        <Box testID="te-end"><End>{NAMES.hebrew}</End></Box>
        <Box testID="te-center"><Center>{NAMES.hebrew}</Center></Box>
        <Box testID="te-wrap"><Wrapped>{NAMES.hebrew}</Wrapped></Box>
        <Box testID="te-lines"><Lines>{`${NAMES.hebrew}\n${NAMES.hebrew}`}</Lines></Box>
        <Box testID="te-field"><TextInput label="Name" defaultValue={NAMES.hebrew} spelling="off" /></Box>
        <Box testID="te-read"><Read testID="te-read-text">{NAMES.mixed}</Read></Box>
        <Box><TextInput label="Into" defaultValue="" testID="te-into" onChange={text => console.error(`te-into: ${JSON.stringify(text)}`)} /></Box>
      </Column>
      <Column>
        {Object.entries(CUTS).map(([id, name]) => (
          <Column key={id}>
            <CutBox testID={`te-cut-end-${id}`}><Name>{name}</Name></CutBox>
            <CutBox testID={`te-cut-fade-${id}`}><Fade>{name}</Fade></CutBox>
          </Column>
        ))}
        <CutBox testID="te-cut-middle"><Middle>{CUTS.one}</Middle></CutBox>
      </Column>
      <Column>
        <Sized><Table label={t`Files`} rows={ROWS} rowKey={row => row.id} columns={COLUMNS} testID="te-table" /></Sized>
        <Sized><List label={t`Files`} items={ROWS.map(row => ({ id: row.id, title: row.name }))} testID="te-list" /></Sized>
      </Column>
    </Page>
  );
};

render(<App />);
