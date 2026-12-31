// A banner over each control that scrolls (T2784), for test/banner_room.py. BANNER_KIND chooses what
// is under it, BANNER_ROWS how many rows, BANNER_SELECTED the one chosen at the start, and
// BANNER_BARE draws the control with no Banner around it, to compare with. The buttons above are the
// app's own side: the banner shown or not, longer words, a row revealed a moment later, and the
// banner taken away a moment later.
import { useState, type FC, type ReactNode } from "react";
import { render, VirtualList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Banner, BannerScroll, Button, DocumentEditor, IconGrid, List, Sidebar, SplitView, Table } from "../../src/index.ts";
import { file } from "@rouge-kit/icons";

//
// Constants.
//

const KIND = process.env.BANNER_KIND ?? "table";
const COUNT = Number(process.env.BANNER_ROWS ?? 40);
const IS_BARE = !!process.env.BANNER_BARE;
const START = process.env.BANNER_SELECTED;

const KEYS = Array.from({ length: COUNT }, (_, i) => `r${i}`);
const ROWS = KEYS.map(id => ({ id, title: `Row ${id}` }));
const SECTIONS = [{ id: "all", items: KEYS.map(id => ({ id, label: `Row ${id}` })) }];
// Short lines, so that they are clear of the banner, which stands in the middle.
const TEXT = KEYS.map(() => "██").join("\n");

const SHORT = "Not saved. Your text is still here.";
const LONG = "Your last change could not be saved. Your text is still here. Keep this window open until it is saved, or save a copy of it somewhere else first.";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const Bar = tiwi.view`
  flex
  flex-row
  gap-2
  p-1
`;

const Under = tiwi.view`
  flex
  flex-col
  flex-1
  min-h-0
`;

const Line = tiwi.view`
  h-6
  ps-3
`;

const LineText = tiwi.text`
  text-sm
  text-primary
`;

const Virtual = tiwi(VirtualList<string>)`
  flex-1
  min-h-0
`;

const Paragraphs = tiwi(BannerScroll)`
  flex-1
`;

const Wide = tiwi.view`
  flex
  flex-col
  w-[900px]
  h-full
`;

const Said = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const Content: FC<{ readonly revealed: string | undefined }> = props => {
  const { revealed } = props;
  const first = START === undefined ? undefined : [START];
  const table = (
    <Table label="Rows" testID="table" rows={ROWS} rowKey={row => row.id} columns={[{ id: "title", title: "Name", value: row => row.title, flex: 1 }]} defaultSelected={first} reveal={revealed} />
  );

  switch (KIND) {
    case "icons":
      return <IconGrid label="Rows" testID="icons" items={ROWS} itemKey={row => row.id} title={row => row.title} icon={() => file} defaultSelected={first} reveal={revealed} />;
    case "sidebar":
      return <Sidebar label="Rows" testID="sidebar" sections={SECTIONS} defaultSelected={START} />;
    case "list":
      return <List label="Rows" testID="list" items={ROWS} defaultSelected={first} reveal={revealed} />;
    case "virtual":
      return (
        <Virtual testID="virtual" items={KEYS} rowHeight={24} getKey={key => key} renderRow={key => (
          <Line role="listitem" aria-label={key} testID={`virtual-${key}`}>
            <LineText>{key}</LineText>
          </Line>
        )} />
      );
    case "editor":
      return <DocumentEditor label="Note" testID="editor" value={TEXT} spelling="off" />;
    case "page":
      return (
        <Paragraphs testID="page">
          {KEYS.map(key => (
            <Line key={key} role="listitem" aria-label={key} testID={`page-${key}`}>
              <LineText>{key}</LineText>
            </Line>
          ))}
        </Paragraphs>
      );
    case "sideways":
      return (
        <BannerScroll isSideways testID="sideways">
          <Wide role="none">{table}</Wide>
        </BannerScroll>
      );
    case "split":
      return (
        <SplitView testID="split" panes={[
          { id: "places", label: "Places", width: 140, minWidth: 100, isSidebar: true, content: <Sidebar label="Places" testID="places" sections={SECTIONS} /> },
          { id: "files", label: "Files", minWidth: 200, content: table },
        ]} />
      );
    default:
      return table;
  }
};

const Fixture: FC = () => {
  const [isShown, setShown] = useState(!process.env.BANNER_HIDDEN);
  const [isLong, setLong] = useState(false);
  const [revealed, setRevealed] = useState<string | undefined>(undefined);
  const [presses, setPresses] = useState(0);
  const content: ReactNode = <Content revealed={revealed} />;
  const dismiss = () => {
    setPresses(n => n + 1);
    setShown(false);
  };

  return (
    <Page>
      <Bar role="none">
        <Button testID="toggle" onPress={() => setShown(is => !is)}>Banner</Button>
        <Button testID="long" onPress={() => setLong(is => !is)}>Words</Button>
        <Button testID="reveal" onPress={() => setTimeout(() => setRevealed(KEYS[KEYS.length - 1]), 1500)}>Reveal</Button>
        <Button testID="later" onPress={() => setTimeout(() => setShown(false), 500)}>Later</Button>
        <Said testID="out-presses" role="status" aria-label={`out-presses=${presses}`}>{presses}</Said>
      </Bar>
      <Under role="none">
        {IS_BARE ? content : (
          <Banner message={isShown ? (isLong ? LONG : SHORT) : undefined} actionLabel="Dismiss" testID="banner" onAction={dismiss}>
            {content}
          </Banner>
        )}
      </Under>
    </Page>
  );
};

render(<Fixture />);
