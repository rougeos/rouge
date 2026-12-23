// What CutTextTooltip does to the layout around it: nothing (test/cut_text_layout.py). Each case is
// a box that takes its size from its content, drawn twice: with the control around its cut names,
// and without. The check asks for the same picture of the two.
//   ct-CASE, ct-CASE-plain   the box with the control, and without it.
//   height   one name in a box 150 pt wide, a line under it: the height comes from the content.
//   lines    the same with a name over two lines.
//   width    a name in a box as wide as its content, at most 150 pt.
//   fits     the same with a name that fits.
//   row      a name and a size beside it, in a row as wide as its content, at most 150 pt.
//   grid     a panel with a heading over a grid of names, as a folder's in the dock.
//   list     the same panel over rows, several elements in one control.
//   ct-popovers              pressed, it shows the panels in a Popover, which is laid out apart from
//                            the page: ct-pop-grid-plain, ct-pop-grid, ct-pop-list-plain,
//                            ct-pop-list, one at a time and in one place; a press outside shows the
//                            next.
import { useState, type FC, type ReactNode } from "react";
import { Button, CutTextTooltip, Popover } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";

//
// Constants.
//

const NAME = "North coast survey 2026 rev 2.pdf";
const SHORT = "Notes.txt";
const ITEMS = [NAME, SHORT, "South coast survey 2026 sheet 12.pdf", "Budget.xlsx", "Harbour plans 2025 final.dwg"];
const CASES = ["height", "lines", "width", "fits", "row", "grid", "list"] as const;
const PANELS = ["grid", "list"] as const;
const POPOVERS = PANELS.flatMap(layout => [{ layout, isAround: false }, { layout, isAround: true }]);

//
// Props.
//

interface NamesProps {
  readonly layout: (typeof PANELS)[number];
  /** The control is around the names. */
  readonly isAround: boolean;
  readonly testID: string;
}

interface CaseProps {
  readonly name: (typeof CASES)[number];
  /** The control is around the names. */
  readonly isAround: boolean;
}

interface InPopoverProps {
  readonly layout: (typeof PANELS)[number];
  /** The control is around the names. */
  readonly isAround: boolean;
  readonly onClose: () => void;
}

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

// Its boxes start at one edge, so that each is as wide as it wants to be.
const Side = tiwi.view`
  flex
  flex-col
  items-start
  gap-2
  w-[320px]
  shrink-0
`;

const Box = tiwi.view`
  flex
  flex-col
  shrink-0
  p-2
  bg-fill-2

  ${{
    size: {
      given: "w-[150px]",
      content: "max-w-[150px]",
      panel: "",
    },
  }}
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  max-w-[150px]
  shrink-0
  p-2
  bg-fill-2
`;

// What the popovers open from.
const Anchor = tiwi.view`
  w-2
  h-2
`;

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  w-[300px]
`;

const GridItem = tiwi.view`
  flex
  flex-col
  items-center
  w-[100px]
  p-1.5
`;

const Row = tiwi.view`
  flex
  flex-row
  w-[300px]
  py-1
`;

const OneLine = tiwi.text`
  text-sm
  text-primary
  truncate-middle
`;

const TwoLines = tiwi.text`
  w-full
  text-center
  text-sm
  text-primary
  line-clamp-2
  truncate-middle
`;

const Plain = tiwi.text`
  shrink-0
  text-sm
  text-secondary
`;

//
// Component.
//

const Names: FC<NamesProps> = props => {
  const { layout, isAround, testID } = props;

  return (
    <>
      <Plain>Downloads</Plain>
      <CutTextTooltip isEnabled={isAround} testID={testID}>
        {layout === "grid"
          ? <Grid>{ITEMS.map((item, i) => <GridItem key={item}><TwoLines testID={`${testID}-${i}`}>{item}</TwoLines></GridItem>)}</Grid>
          : ITEMS.map(item => <Row key={item}><OneLine>{item}</OneLine></Row>)}
      </CutTextTooltip>
    </>
  );
};

const InPopover: FC<InPopoverProps> = props => {
  const { layout, isAround, onClose } = props;
  const testID = isAround ? `ct-pop-${layout}` : `ct-pop-${layout}-plain`;

  return (
    <Popover label={t`Downloads`} anchor="ct-anchor" align="start" testID={testID} onClose={onClose}>
      <Names layout={layout} isAround={isAround} testID={`${testID}-names`} />
    </Popover>
  );
};

const Case: FC<CaseProps> = props => {
  const { name, isAround } = props;
  const testID = isAround ? `ct-${name}` : `ct-${name}-plain`;
  const around = (names: ReactNode) => <CutTextTooltip isEnabled={isAround} testID={`${testID}-names`}>{names}</CutTextTooltip>;

  switch (name) {
    case "height": return <Box $size="given" testID={testID}>{around(<OneLine testID={`${testID}-text`}>{NAME}</OneLine>)}<Plain>12 MB</Plain></Box>;
    case "lines": return <Box $size="given" testID={testID}>{around(<TwoLines>{NAME}</TwoLines>)}<Plain>12 MB</Plain></Box>;
    case "width": return <Box $size="content" testID={testID}>{around(<OneLine>{NAME}</OneLine>)}</Box>;
    case "fits": return <Box $size="content" testID={testID}>{around(<OneLine>{SHORT}</OneLine>)}</Box>;
    case "row": return <Line testID={testID}>{around(<OneLine>{NAME}</OneLine>)}<Plain>12 MB</Plain></Line>;
    case "grid":
    case "list": return <Box $size="panel" testID={testID}><Names layout={name} isAround={isAround} testID={`${testID}-names`} /></Box>;
  }
};

const App: FC = () => {
  // How many popovers were shown before this one.
  const [shown, setShown] = useState<number | undefined>(undefined);
  const popover = shown === undefined ? undefined : POPOVERS[shown];

  return shown === undefined ? (
    <Page>
      <Side>{CASES.map(name => <Case key={name} name={name} isAround />)}</Side>
      <Side>
        {CASES.map(name => <Case key={name} name={name} isAround={false} />)}
        <Button size="small" testID="ct-popovers" onPress={() => setShown(0)}><Tr>In popovers</Tr></Button>
      </Side>
    </Page>
  ) : (
    <Page>
      <Anchor testID="ct-anchor" />
      {popover ? <InPopover key={shown} layout={popover.layout} isAround={popover.isAround} onClose={() => setShown(shown + 1)} /> : undefined}
    </Page>
  );
};

render(<App />);
