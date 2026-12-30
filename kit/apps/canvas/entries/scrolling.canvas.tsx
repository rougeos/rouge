// Scrolling: the framework's own scrolling, as every scrolling element has it on every platform
// (kit/docs/scrolling.md, "As a native Mac list"): a long list, to flick and glide and reach its
// ends, and a short one, which a flick takes to its end at once. Started with
// KIT_SCROLL_RECORD=FILE, the window records every scroll event and every drawn offset of both
// lists, for tests/bench/scroll_analyze.py; kit/apps/canvas/dev/open-appkit-ref opens a native
// AppKit list the size of the long one beside it (kit/apps/canvas/README.md, "Glide and stretch").
import { memo, useEffect, useState, type FC, type ReactNode } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { DocumentEditor, List as KitList, RadioGroup, Table, TextArea, TextInput } from "@rouge-kit/components";
import { request, TemplateList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type Launch = "native" | "chosen";

type ShortRecord = { key: string; name: string };

//
// Constants.
//

// Long enough for a flick to glide and reach an end; short enough to open at once. The same rows
// as the AppKit reference's (60 of 28 points).
const ROWS = Array.from({ length: 60 }, (_, i) => i);
// A short list: 12 rows in a view 196 points (7 rows) tall.
const FEW_ROWS = Array.from({ length: 12 }, (_, i) => i);

const LONG = Array.from({ length: 100 }, (_, i) => i);
const SHORT = Array.from({ length: 14 }, (_, i) => i);
// A short list, its bar long: pulled past an end, the bar shrinks by what the stretch leaves
// empty, held to that end.
const TWENTY = Array.from({ length: 20 }, (_, i) => i);
const WIDE = Array.from({ length: 40 }, (_, i) => i);
const LINES = LONG.map((i) => `Line ${i + 1}`).join("\n");

const FEW = Array.from({ length: 5 }, (_, i) => i);
const FEW_ITEMS = FEW.map((i) => ({ id: String(i), title: `Row ${i + 1}` }));
const NAME_COLUMNS = [{ id: "name", title: "Name", value: (row: { readonly id: string }) => row.id }];
const FEW_RECORDS: ShortRecord[] = FEW.map((i) => ({ key: String(i), name: `Row ${i + 1}` }));

// How fast a flick's glide starts, for the whole window (T080): as a native list launches it
// (fitted on the owner's recordings; the default, their choice), or as they first felt it in
// "Scrolling: compare".
const LAUNCHES: { value: Launch; label: string }[] = [
  { value: "native", label: "Launch: as a native list" },
  { value: "chosen", label: "Launch: as first chosen (longer)" },
];

const GRID = Array.from({ length: 20 }, (_, i) => i);

//
// Props.
//

interface RowsProps {
  readonly rows: number[];
}

interface RowProps {
  readonly i: number;
}

interface PaneProps {
  readonly title: string;
  readonly children: ReactNode;
}

interface NoteProps {
  readonly text: string;
  readonly shouldBounce: boolean;
  readonly testID: string;
}

interface ShortTemplateProps {
  readonly testID: string;
  readonly shouldBounce: boolean;
}

//
// Style.
//

const Stripe = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  px-3

  ${{
    shaded: "bg-fill-1",
  }}
`;

const RowText = tiwi.text`
  text-xs
  text-primary
`;

const PaneBox = tiwi.view`
  flex
  flex-col
  grow
  min-w-0
  gap-1
`;

const PaneTitle = tiwi.text`
  text-xs
  font-medium
  text-secondary
  px-1
`;

const PaneFrame = tiwi.view`
  flex
  flex-col
  border
  border-line-0
  bg-surface-1
`;

// The first row's lists in "Scroll bar", and the lists of the entries after it, are a fixed 364
// points (13 rows) tall; the short list with the long bar is 252 (9 rows).
const Tall = tiwi.scroll`
  h-[364px]
  shrink-0
`;

// Everything a list scrolls, in one element: its place in a frame says how far the list had scrolled.
const Content = tiwi.view`
  flex
  flex-col
  shrink-0
`;

const FieldBox = tiwi.view`
  flex
  flex-col
`;

const FieldPage = tiwi.input`
  h-[364px]
  w-full
  p-3
  text-sm
  text-primary-solid
  bg-surface-1
`;

const Low = tiwi.scroll`
  h-[252px]
  shrink-0
`;

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  gap-4
  p-4
`;

const PaneRow = tiwi.view`
  flex
  flex-row
  shrink-0
  gap-4
`;

const WideFrame = tiwi.view`
  flex
  flex-col
  h-16
  border
  border-line-0
  bg-surface-1
`;

const WideScroll = tiwi.scroll`
  grow
  min-w-0
`;

const ColumnCell = tiwi.view`
  flex
  items-center
  justify-center
  w-24
  h-full

  ${{
    shaded: "bg-fill-1",
  }}
`;

const Strip = tiwi.view`
  flex
  flex-row
  w-full
  gap-4
  p-4
`;

const InsetTitle = tiwi.text`
  text-xs
  font-medium
  text-secondary
  px-1
  truncate
`;

const Card = tiwi.view`
  flex
  flex-col
  h-[364px]
  rounded-3xl
  overflow-hidden
  bg-surface-1
`;

const InnerCard = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  rounded-lg
  overflow-hidden
  bg-surface-1
`;

const BareBox = tiwi.view`
  flex
  flex-col
  h-[364px]
  rounded-3xl
`;

const SquareBox = tiwi.view`
  relative
  flex
  flex-col
  h-[364px]
  bg-surface-1
`;

const CardHead = tiwi.view`
  h-11
  shrink-0
`;

const CardFoot = tiwi.view`
  h-1
  shrink-0
`;

const Grown = tiwi.scroll`
  grow
  min-h-0
`;

const Roomy = tiwi.scroll`
  grow
  min-h-0
  pt-11
`;

const RoundScroll = tiwi(Tall)`
  rounded-4xl
  corner-continuous
  bg-surface-2
`;

const RoundFrame = tiwi.view`
  flex
  flex-col
  rounded-4xl
  corner-continuous
  overflow-hidden
  border
  border-line-0
  bg-surface-1
`;

const UnderFrame = tiwi.view`
  relative
  flex
  flex-col
  h-[364px]
  shrink-0
  rounded-lg
  border
  border-line-0
  bg-surface-1
  overflow-hidden
`;

const UnderScroll = tiwi.scroll`
  grow
  min-h-0
  scroll-bar-inset-t-11
`;

const BarSpace = tiwi.view`
  h-11
  shrink-0
`;

const OverBar = tiwi.view`
  absolute
  top-0
  left-0
  right-0
  h-11
  flex
  flex-row
  items-center
  px-3
  bg-surface-2/80
  border-b
  border-line-0
`;

const OverBarTitle = tiwi.text`
  text-xs
  font-medium
  text-primary
`;

const BouncyScroll = tiwi(Tall)`
  bounce-always-y
`;

const ShortList = tiwi(TemplateList<ShortRecord>)`
  h-[364px]
  shrink-0
  w-full
  rounded-lg
  bg-surface

  ${{
    bouncy: "bounce-always-y",
  }}
`;

const ShortRow = tiwi.view`
  w-full
  h-7
  px-3
  justify-center
`;

const ListBox = tiwi.view`
  flex
  flex-col
  h-[364px]
  shrink-0
`;

const FullStrip = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  gap-4
  p-4
`;

const Side = tiwi.view`
  flex
  flex-col
  w-56
  shrink-0
  gap-2
  px-1
`;

const SideTitle = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Paragraph = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-full
`;

const FullPane = tiwi.view`
  flex
  flex-col
  grow
  min-w-0
  h-full
  gap-1
`;

const FillFrame = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  rounded-lg
  border
  border-line-0
  bg-surface-1
`;

const FillScroll = tiwi.scroll`
  grow
  min-h-0
`;

const ShortScroll = tiwi.scroll`
  h-[196px]
  shrink-0
`;

const GridColumn = tiwi.view`
  flex
  flex-col
`;

const GridRow = tiwi.view`
  flex
  flex-row
`;

const Cell = tiwi.view`
  flex
  items-center
  justify-center
  w-20
  h-20

  ${{
    shaded: "bg-fill-1",
  }}
`;

const CellText = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const RowsBody: FC<RowsProps> = props => {
  const { rows } = props;
  return (
    <>
      {rows.map((i) => (
        <Stripe key={i} $shaded={i % 2 === 0}>
          <RowText>{`Row ${i + 1}`}</RowText>
        </Stripe>
      ))}
    </>
  );
};

const Rows = memo(RowsBody) as typeof RowsBody;

const Row: FC<RowProps> = props => {
  const { i } = props;
  return (
    <Stripe $shaded={i % 2 === 0}>
      <RowText>{`Row ${i + 1}`}</RowText>
    </Stripe>
  );
};

const Pane: FC<PaneProps> = props => {
  const { title, children } = props;
  return (
    <PaneBox>
      <PaneTitle>{title}</PaneTitle>
      <PaneFrame>{children}</PaneFrame>
    </PaneBox>
  );
};

const Note: FC<NoteProps> = props => {
  const { text, shouldBounce, testID } = props;
  const [value, setValue] = useState(text);

  return <DocumentEditor label="Note" value={value} shouldBounce={shouldBounce} testID={testID} onChange={setValue} />;
};

const ShortTemplate: FC<ShortTemplateProps> = props => {
  const { testID, shouldBounce } = props;
  return (
    <ShortList items={FEW_RECORDS} keyField="key" rowHeight={28} testID={testID} $bouncy={shouldBounce}
      row={(r) => (
        <ShortRow role="listitem" aria-label={r.name}>
          <RowText>{r.name}</RowText>
        </ShortRow>
      )} />
  );
};

const GridBody: FC = () => (
  <GridColumn>
    {GRID.map((r) => (
      <GridRow key={r}>
        {GRID.map((c) => (
          <Cell key={c} $shaded={(r + c) % 2 === 0}>
            <CellText>{`${c + 1}, ${r + 1}`}</CellText>
          </Cell>
        ))}
      </GridRow>
    ))}
  </GridColumn>
);

const Grid = memo(GridBody) as typeof GridBody;

//
// Entries.
//

// The overlay scroll bar every scrolling element draws (kit/docs/scrolling.md, "The overlay
// scroll bar"): a long list, one that barely overflows, a horizontal strip, and a list without a
// bar (scrollBar={false}), then the horizontal strip, then a short list whose bar is long. The first row's lists are a fixed 364 points (13 rows) tall, so each is what its
// title says at any window size: "Just over" is one row longer than it shows. The stage's
// appearance gives the light and the dark bar (`kit-canvas stage dark`; snapshots take both).
export const Bar = entry("Scroll bar", () => (
  <Page>
    <PaneRow>
      <Pane title="Long (100 rows)">
        <Tall testID="bar-long">
          <Content testID="bar-long-content">{LONG.map((i) => <Row key={i} i={i} />)}</Content>
        </Tall>
      </Pane>
      <Pane title="Just over (14 rows in 13)">
        <Tall testID="bar-short">{SHORT.map((i) => <Row key={i} i={i} />)}</Tall>
      </Pane>
      <Pane title="No bar">
        <Tall testID="bar-none" scrollBar={false}>{LONG.map((i) => <Row key={i} i={i} />)}</Tall>
      </Pane>
    </PaneRow>
    <WideFrame>
      <WideScroll testID="bar-wide" horizontal>
        {WIDE.map((i) => (
          <ColumnCell key={i} $shaded={i % 2 === 0}>
            <RowText>{`Column ${i + 1}`}</RowText>
          </ColumnCell>
        ))}
      </WideScroll>
    </WideFrame>
    <PaneRow>
      <Pane title="Short (20 rows in 9): pull past an end, the bar shrinks">
        <Low testID="bar-twenty">{TWENTY.map((i) => <Row key={i} i={i} />)}</Low>
      </Pane>
    </PaneRow>
  </Page>
), { group: "Lab/Scrolling" });

// The bar's insets (kit/docs/scrolling.md, "Insets"): a list with rounded corners of its own
// keeps its bar clear of them, and so does one rounded by a frame around it, with nothing written
// (T2336); a list under a bar laid over it starts its bar on the bar's edge (scroll-bar-inset-t-11, 44 points) and, with no
// rounded corner of its own, ends it on its bottom edge (T176). The lists are a
// fixed 364 points tall.
export const BarInsets = entry("Scroll bar: insets", () => (
  <Strip>
    <PaneBox>
      <InsetTitle>Rounded itself (20 pt)</InsetTitle>
      <RoundScroll testID="bar-round">
        {LONG.map((i) => <Row key={i} i={i} />)}
      </RoundScroll>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Rounded by its frame</InsetTitle>
      <RoundFrame>
        <Tall testID="bar-round-frame">{LONG.map((i) => <Row key={i} i={i} />)}</Tall>
      </RoundFrame>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Under a bar (44 pt)</InsetTitle>
      <UnderFrame>
        <UnderScroll testID="bar-under">
          <BarSpace />
          {LONG.map((i) => <Row key={i} i={i} />)}
        </UnderScroll>
        <OverBar>
          <OverBarTitle>A bar over the list</OverBarTitle>
        </OverBar>
      </UnderFrame>
    </PaneBox>
  </Strip>
), { group: "Lab/Scrolling" });

// A multi-line field that scrolls by itself has the bar too (T2738): a page filling a rounded
// card, as a document does, and a text area. A short text, a growing field that still fits and a
// single-line field have none. The check `scroll-bar.field.*` reads this entry.
export const BarFields = entry("Scroll bar: fields", () => (
  <Strip>
    <PaneBox>
      <InsetTitle>A page in a card (16 pt)</InsetTitle>
      <Card testID="box-page">
        <FieldPage testID="field-page" multiline aria-label="Page" defaultValue={LINES} />
      </Card>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Text area</InsetTitle>
      <FieldBox testID="box-area">
        <TextArea testID="field-area" label="Text area" defaultValue={LINES} minLines={8} maxLines={8} spelling="off" />
      </FieldBox>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Short, growing, one line</InsetTitle>
      <TextArea testID="field-short" label="Short" defaultValue={"Line 1\nLine 2"} spelling="off" />
      <TextArea testID="field-grow" label="Growing" defaultValue={"Line 1\nLine 2"} isGrowing />
      <TextInput testID="field-one" label="One line" defaultValue={LINES.replaceAll("\n", " ")} />
    </PaneBox>
    <PaneBox>
      <InsetTitle>A list beside the fields</InsetTitle>
      <Tall testID="bar-outside">{LONG.map((i) => <Row key={i} i={i} />)}</Tall>
    </PaneBox>
  </Strip>
), { group: "Lab/Scrolling" });

// What stands around a list, and what its bar makes of it with nothing written (T2336): a frame's
// corners where the bar meets them, and a content inset only where something lies over it. Every
// pane is 364 points tall; the check `scroll-bar.corner.frame-*` reads each bar's ends.
export const BarFrames = entry("Scroll bar: frames", () => (
  <Strip>
    <PaneBox>
      <InsetTitle>Flush (16 pt)</InsetTitle>
      <Card>
        <Grown testID="frame-flush">{LONG.map((i) => <Row key={i} i={i} />)}</Grown>
      </Card>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Under a header</InsetTitle>
      <Card>
        <CardHead />
        <Grown testID="frame-header">{LONG.map((i) => <Row key={i} i={i} />)}</Grown>
      </Card>
    </PaneBox>
    <PaneBox>
      <InsetTitle>4 pt short of the end</InsetTitle>
      <Card>
        <Grown testID="frame-short">{LONG.map((i) => <Row key={i} i={i} />)}</Grown>
        <CardFoot />
      </Card>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Two frames (16, 8)</InsetTitle>
      <Card>
        <InnerCard>
          <Grown testID="frame-nested">{LONG.map((i) => <Row key={i} i={i} />)}</Grown>
        </InnerCard>
      </Card>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Nothing painted</InsetTitle>
      <BareBox>
        <Grown testID="frame-bare">{LONG.map((i) => <Row key={i} i={i} />)}</Grown>
      </BareBox>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Room of its own</InsetTitle>
      <SquareBox>
        <Roomy testID="frame-room">{LONG.map((i) => <Row key={i} i={i} />)}</Roomy>
      </SquareBox>
    </PaneBox>
    <PaneBox>
      <InsetTitle>Room, a bar over it</InsetTitle>
      <SquareBox>
        <Roomy testID="frame-over">{LONG.map((i) => <Row key={i} i={i} />)}</Roomy>
        <OverBar>
          <OverBarTitle>A bar</OverBarTitle>
        </OverBar>
      </SquareBox>
    </PaneBox>
  </Strip>
), { group: "Lab/Scrolling" });

// A list whose rows fit: with bounce-always-y a drag still stretches it and springs it back, as
// the long list does at its top; without, nothing moves. No bar shows on either (nothing to
// scroll). The lists are a fixed 364 points tall.
export const Bounce = entry("Bounce when it fits", () => (
  <Strip>
    <Pane title="5 rows, bounce-always-y">
      <BouncyScroll testID="bounce-on">{FEW.map((i) => <Row key={i} i={i} />)}</BouncyScroll>
    </Pane>
    <Pane title="5 rows, without">
      <Tall testID="bounce-off">{FEW.map((i) => <Row key={i} i={i} />)}</Tall>
    </Pane>
    <Pane title="100 rows, at its top">
      <Tall testID="bounce-long">{LONG.map((i) => <Row key={i} i={i} />)}</Tall>
    </Pane>
  </Strip>
), { group: "Lab/Scrolling" });

// The same with the lists: a short List (its `bounce` prop) and a short template list (the class),
// each with and without.
export const BounceLists = entry("Bounce when it fits: lists", () => (
  <Strip>
    <Pane title="List, bounce">
      <ListBox><KitList label="Five rows" items={FEW_ITEMS} shouldBounce testID="bl-on" /></ListBox>
    </Pane>
    <Pane title="List">
      <ListBox><KitList label="Five rows" items={FEW_ITEMS} testID="bl-off" /></ListBox>
    </Pane>
    <Pane title="Template, bounce">
      <ShortTemplate testID="bt-on" shouldBounce />
    </Pane>
    <Pane title="Template">
      <ShortTemplate testID="bt-off" shouldBounce={false} />
    </Pane>
    <Pane title="100 rows">
      <Tall testID="bl-long">{LONG.map((i) => <Row key={i} i={i} />)}</Tall>
    </Pane>
  </Strip>
), { group: "Lab/Scrolling" });

// Lists and tables with no rows: with `shouldBounce` their empty state stretches under a drag
// and springs back, as their rows would; without, it stays.
export const BounceEmpty = entry("Bounce when it fits: empty", () => (
  <Strip>
    <Pane title="Empty List, bounce">
      <ListBox><KitList label="No rows" items={[]} shouldBounce testID="el-on" /></ListBox>
    </Pane>
    <Pane title="Empty List">
      <ListBox><KitList label="No rows" items={[]} testID="el-off" /></ListBox>
    </Pane>
    <Pane title="Empty Table, bounce">
      <ListBox><Table label="No rows" columns={NAME_COLUMNS} rows={[]} rowKey={(row) => row.id} shouldBounce testID="et-on" /></ListBox>
    </Pane>
    <Pane title="Empty Table">
      <ListBox><Table label="No rows" columns={NAME_COLUMNS} rows={[]} rowKey={(row) => row.id} testID="et-off" /></ListBox>
    </Pane>
    <Pane title="100 rows">
      <Tall testID="el-long">{LONG.map((i) => <Row key={i} i={i} />)}</Tall>
    </Pane>
  </Strip>
), { group: "Lab/Scrolling" });

// The document editor: with `shouldBounce` a text of one line stretches under a drag and springs
// back, without it it stays. A long one scrolls as ever, with its bar, either way.
export const BounceEditor = entry("Bounce when it fits: editor", () => (
  <Strip>
    <Pane title="One line, bounce">
      <ListBox testID="de-on"><Note text="One line" shouldBounce testID="de-on-editor" /></ListBox>
    </Pane>
    <Pane title="One line">
      <ListBox testID="de-off"><Note text="One line" shouldBounce={false} testID="de-off-editor" /></ListBox>
    </Pane>
    <Pane title="100 lines, bounce">
      <ListBox testID="de-many"><Note text={LINES} shouldBounce testID="de-many-editor" /></ListBox>
    </Pane>
    <Pane title="100 rows">
      <Tall testID="de-long">{LONG.map((i) => <Row key={i} i={i} />)}</Tall>
    </Pane>
  </Strip>
), { group: "Lab/Scrolling" });

export const Glide = entry("Glide and stretch", () => {
  const k = useKnobs({ launch: knob<Launch>("native", ["native", "chosen"]) });
  useEffect(() => { request({ op: "launch", launch: k.launch }); }, [k.launch]);
  // Back to the defaults when the entry goes away: the settings are the window's.
  useEffect(() => () => {
    request({ op: "launch", launch: "native" });
  }, []);
  return (
    <FullStrip>
      <Side>
        <SideTitle>Our scrolling, as a native Mac list</SideTitle>
        <Paragraph>
          Every scrolling element, on every platform. After a flick the list glides on the curve a native Mac list draws, from the speed of your last movements. Pulled past an end it stretches less the further you pull, and less in a short list, then springs back without overshooting.
        </Paragraph>
        <Paragraph>
          A mouse wheel on a Mac moves 10 points a line, at once.
        </Paragraph>
        <RadioGroup label="Launch" testID="launch" size="small" options={LAUNCHES} value={k.launch} onChange={(v) => setKnobs({ launch: v })} />
        <Paragraph>
          A native list's launch is the default. The first one you chose carries the same flick about 2.5 times as far.
        </Paragraph>
      </Side>
      <FullPane>
        <PaneTitle>Long (60 rows)</PaneTitle>
        <FillFrame>
          <FillScroll testID="scroll-long">
            <Rows rows={ROWS} />
          </FillScroll>
        </FillFrame>
      </FullPane>
      <PaneBox>
        <PaneTitle>Short (12 rows in 7)</PaneTitle>
        <PaneFrame>
          <ShortScroll testID="scroll-short">
            <Rows rows={FEW_ROWS} />
          </ShortScroll>
        </PaneFrame>
      </PaneBox>
    </FullStrip>
  );
}, { group: "Lab/Scrolling" });

// Panning a view that scrolls both ways (kit/docs/scrolling.md, "Both ways"): the same large
// grid twice. On the left, as lists and tables want, a trackpad gesture moves only the axis it
// mostly goes along (panning="locked", the default); on the right it moves both, following the
// fingers in any direction (panning="free", as the canvas's own stage does), each axis gliding
// on from its own speed and stretching at its own edges. A mouse wheel is the same in both.
export const Panning = entry("Panning both ways", () => (
  <FullStrip>
    <FullPane>
      <PaneTitle>Locked: one axis at a time</PaneTitle>
      <FillFrame>
        <FillScroll testID="pan-locked" horizontal vertical>
          <Grid />
        </FillScroll>
      </FillFrame>
    </FullPane>
    <FullPane>
      <PaneTitle>Free: both axes, as the fingers go</PaneTitle>
      <FillFrame>
        <FillScroll testID="pan-free" horizontal vertical panning="free">
          <Grid />
        </FillScroll>
      </FillFrame>
    </FullPane>
  </FullStrip>
), { group: "Lab/Scrolling" });
