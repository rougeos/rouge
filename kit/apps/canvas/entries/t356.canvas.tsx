// T356 probe (never merged): entries that first need a script's fallback font, for measuring
// what loading it before drawing costs (t356-probe/fallback-cost.py).
import { entry } from "@rouge-kit/canvas";
import { Text } from "@rouge-kit/components";
import { TemplateList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

type Row = { id: number; name: string };

const HEBREW = "כותרת ארוכה מדי בשביל השורה שלה";
const ARABIC = "عنوان طويل جدا بالنسبة إلى السطر";

// Latin rows on the first screens; from row 60 on, every row is Arabic, so a fling brings the
// first Arabic text into view in the middle of the scroll.
const rows: Row[] = Array.from({ length: 2000 }, (_, i) => ({ id: i + 1, name: i < 60 ? `Latin row ${i + 1}` : `${ARABIC} ${i + 1}` }));

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-4
`;

const Rows = tiwi(TemplateList<Row>)`
  w-full
  h-full
`;

const RowBox = tiwi.view`
  flex
  flex-row
  items-center
  h-6
  px-2.5
`;

const Name = tiwi.text`
  text-xs
  text-primary
`;

const lines = (s: string) => Array.from({ length: 6 }, (_, i) => <Text key={i}>{`${s} ${i + 1}`}</Text>);

export const T356Latin = entry("T356 Latin", () => <Page>{lines("A line of Latin text")}</Page>, { group: "Lab/T356", size: [480, 320] });
export const T356Hebrew = entry("T356 Hebrew", () => <Page>{lines(HEBREW)}</Page>, { group: "Lab/T356", size: [480, 320] });
export const T356Arabic = entry("T356 Arabic", () => <Page>{lines(ARABIC)}</Page>, { group: "Lab/T356", size: [480, 320] });
export const T356List = entry("T356 list", () => (
  <Rows items={rows} keyField="id" rowHeight={24} testID="t356-list"
    row={(r) => (
      <RowBox>
        <Name>{r.name}</Name>
      </RowBox>
    )} />
), { group: "Lab/T356", size: [480, 320] });
