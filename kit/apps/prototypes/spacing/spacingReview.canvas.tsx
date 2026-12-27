// The review of the base controls' spaces (T454): one entry a family, today at the left and by the
// recipes (kit/docs/spacing.md) at the right, with a switch that draws the spaces in color. What
// already follows the recipes is drawn once, under them. Each page has a hidden entry with the
// switch on, for the pictures.
import { entry } from "@rouge-kit/canvas";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Button, ButtonGroup, Checkbox, Column, IconButton, RadioGroup, Row, Select, Slider, Switch, ToolbarGroup } from "@rouge-kit/components";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { CopyBar } from "./copyBar.tsx";
import { CopyCodeView } from "./copyCodeView.tsx";
import { CopyDialog } from "./copyDialog.tsx";
import { CopyField } from "./copyField.tsx";
import { CopyFiles } from "./copyFiles.tsx";
import { CopyList } from "./copyList.tsx";
import { CopyMenu } from "./copyMenu.tsx";
import { CopyPopover } from "./copyPopover.tsx";
import { CopyQuickLook } from "./copyQuickLook.tsx";
import { CopySegments } from "./copySegments.tsx";
import { CopySelect } from "./copySelect.tsx";
import { CopySidebar } from "./copySidebar.tsx";
import { CopyTable } from "./copyTable.tsx";
import { CopyTextArea } from "./copyTextArea.tsx";
import { CopyToolbar } from "./copyToolbar.tsx";
import { CopyTooltip } from "./copyTooltip.tsx";
import { Marked } from "./marked.tsx";
import { MarkedButton } from "./markedButton.tsx";
import { ReviewPage } from "./reviewPage.tsx";
import { ReviewPair } from "./reviewPair.tsx";
import { ReviewSame } from "./reviewSame.tsx";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const PAGE = { group: "Foundations/Spacing", background: "sunken" as const, padding: 24 };
const LAB = { ...PAGE, group: "Lab/Spacing", hidden: true };

const VIEWS = [
  { key: "list", label: t`List` },
  { key: "grid", label: t`Grid` },
  { key: "columns", label: t`Columns` },
];

const FORMATS = [{ value: "pdf", label: t`PDF` }];

const SORTS = [
  { value: "name", label: t`Name` },
  { value: "date", label: t`Date` },
];

//
// Style.
//

const Form = tiwi(Row)`
  items-start
  gap-6
`;

const Fields = tiwi(Column)`
  gap-3
  w-[200px]
`;

const Rows = tiwi(Column)`
  gap-6
  w-[280px]
`;

const TableBox = tiwi(Column)`
  w-[560px]
  pb-3
`;

// Room for the lists that open over their selects: a row and the list's edge above each and below.
const SelectRow = tiwi(Row)`
  items-start
  gap-12
  px-2
  py-9
`;

const SliderBox = tiwi(Column)`
  w-[160px]
`;

//
// Pages.
//

const buttons = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewPair
      title={t`Text field, text area`}
      today={t`The area's text starts 7 pt from its top, a field's 4.`}
      proposed={t`6 pt: three lines are as tall as two controls 12 apart.`}
      other={t`4 pt, as a field; macOS's fields of several lines have it.`}
    >
      <Form>
        <Fields>
          <CopyField text={t`Quarterly Report`} size="regular" />
          <Select label={t`Format`} options={FORMATS} defaultValue="pdf" />
        </Fields>
        <Fields><CopyTextArea /></Fields>
      </Form>
    </ReviewPair>
    <ReviewSame title={t`Already right`} note={t`Buttons, icon buttons, joined buttons, a select, groups of buttons: nothing changes.`}>
      <MarkedButton size="small" />
      <MarkedButton size="regular" />
      <MarkedButton size="large" />
      <ButtonGroup>
        <Button>Cancel</Button>
        <Marked>
          <Button variant="primary">Save</Button>
          <SpaceMark value={8} left={-8} top={0} width={8} height={24} number="below" />
        </Marked>
      </ButtonGroup>
      <ToolbarGroup label={t`Navigation`}>
        <IconButton icon={chevronLeft} label={t`Back`} />
        <Marked>
          <IconButton icon={chevronRight} label={t`Forward`} />
          <SpaceMark value={4} left={-4} top={0} width={4} height={24} number="below" />
        </Marked>
      </ToolbarGroup>
    </ReviewSame>
  </ReviewPage>
);

const choices = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewPair
      title={t`Segmented control`}
      today={t`Its first label is 10 pt in, a button's is 8.`}
      proposed={t`8 pt in, as a button's. Each segment is 4 pt narrower: 12 pt over these three.`}
      isAgreed
    >
      <Form>
        <CopySegments segments={VIEWS} size="regular" />
        <MarkedButton size="regular" />
      </Form>
    </ReviewPair>
    <ReviewSame title={t`Already right`} note={t`Checkbox, radio buttons, switch, slider: nothing changes.`}>
      <Marked>
        <Checkbox isInitiallyChecked>Include comments</Checkbox>
        <SpaceMark value={6} left={14} top={0} width={6} height={24} number="below" />
      </Marked>
      <Marked>
        <RadioGroup label={t`Sort by`} options={SORTS} defaultValue="name" />
        <SpaceMark value={6} left={14} top={0} width={6} height={48} number="below" />
      </Marked>
      <Marked>
        <Switch isInitiallyChecked>Wi-Fi</Switch>
        <SpaceMark value={6} right={38} top={0} width={6} height={24} number="below" />
      </Marked>
      <SliderBox><Slider label={t`Volume`} max={100} defaultValue={40} /></SliderBox>
    </ReviewSame>
  </ReviewPage>
);

const lists = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewPair
      title={t`Sidebar, list, table: one row for all three`}
      today={t`Icons at 16, 19 and 18 pt from the edge; names at 38, 38 and 42.`}
      proposed={t`Icons at 16, names at 38, in all three. The list is 2 pt taller; its text does not move.`}
      isAgreed
    >
      <Rows>
        <CopySidebar />
        <CopyList />
        <CopyTable rows={3} isNameOnly />
      </Rows>
    </ReviewPair>
  </ReviewPage>
);

const menus = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewPair
      title={t`Menu`}
      today={t`9 pt from an icon to its label, 10 at a row's sides.`}
      proposed={t`8 pt from an icon to its label. Nothing else moves.`}
      other={t`8 there, and 8 at the sides: a row is a control.`}
    >
      <CopyMenu />
    </ReviewPair>
  </ReviewPage>
);

const selects = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewPair
      title={t`A select, and its open list over it: small, regular, large`}
      today={t`Orange: the select. Its row is 4 and 2 pt wider a side, and rounder. Large fits.`}
      proposed={t`The row has its select's sides and corner, at every size: the same shape.`}
    >
      <SelectRow>
        <CopySelect size="small" />
        <CopySelect size="regular" />
        <CopySelect size="large" />
      </SelectRow>
    </ReviewPair>
  </ReviewPage>
);

const tables = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewPair
      title={t`Files' list, with its folders and its pictures`}
      today={t`Title and icons at 18, names at 42. Two columns' texts are 16 pt apart.`}
      proposed={t`Title and icons at 16, names at 38: 6 pt more for a name. Texts 12 pt apart.`}
    >
      <TableBox><CopyFiles /></TableBox>
    </ReviewPair>
  </ReviewPage>
);

const panels = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewPair
      title={t`Dialog`}
      today={t`14 pt at its top, 16 at its sides and bottom.`}
      proposed={t`20 on every side for now, macOS's edge; fields 12 apart. 22 pt taller.`}
      isAgreed
    >
      <CopyDialog />
    </ReviewPair>
    <ReviewPair
      title={t`Popover`}
      today={t`4 pt from its button; a menu and a tooltip are 2.`}
      proposed={t`2 pt, as they are.`}
      isAgreed
    >
      <CopyPopover />
    </ReviewPair>
    <ReviewPair
      title={t`Quick Look's header`}
      today={t`10 pt around its buttons; a toolbar has 8.`}
      proposed={t`8 pt, as a toolbar: 4 pt shorter.`}
      isAgreed
    >
      <CopyQuickLook />
    </ReviewPair>
    <ReviewPair
      title={t`Code view`}
      today={t`Copy is 8 pt from the top and 6 from the end. The numbers are 20 pt from the code.`}
      proposed={t`8 and 8; the code 8 pt nearer its numbers. The note is a box of text: 4 pt taller.`}
      isAgreed
    >
      <CopyCodeView />
    </ReviewPair>
  </ReviewPage>
);

const toolbars = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewPair
      title={t`Toolbar`}
      today={t`10 pt between its items, 8 around them.`}
      proposed={t`8 and 8. With the narrower segments, 18 pt more room for the title.`}
    >
      <CopyToolbar />
    </ReviewPair>
    <ReviewPair
      title={t`A bar with no window controls: full screen`}
      today={t`12 pt before the first control, 8 after the last.`}
      proposed={t`8 and 8.`}
    >
      <CopyBar />
    </ReviewPair>
  </ReviewPage>
);

const feedback = (isShown: boolean) => (
  <ReviewPage isInitiallyShown={isShown}>
    <ReviewSame title={t`Already right`} note={t`Tooltip and key caps: nothing changes. An empty state has its own round (T951) and takes the recipe.`}>
      <CopyTooltip />
    </ReviewSame>
  </ReviewPage>
);

//
// Entries.
//

export const Buttons = entry("Spacing review: buttons and fields", () => buttons(false), { ...PAGE, size: [1428, 300] });
export const Choices = entry("Spacing review: choices", () => choices(false), { ...PAGE, size: [1312, 290] });
export const Lists = entry("Spacing review: lists", () => lists(false), { ...PAGE, size: [1312, 510] });
export const Menus = entry("Spacing review: menu", () => menus(false), { ...PAGE, size: [1428, 290] });
export const Selects = entry("Spacing review: a select and its list", () => selects(true), { ...PAGE, size: [1312, 270] });
export const Tables = entry("Spacing review: Files' list", () => tables(false), { ...PAGE, size: [1312, 440] });
export const Panels = entry("Spacing review: panels and dialogs", () => panels(false), { ...PAGE, size: [1312, 1040] });
export const Toolbars = entry("Spacing review: toolbars", () => toolbars(false), { ...PAGE, size: [1312, 370] });
export const Feedback = entry("Spacing review: feedback", () => feedback(false), { ...PAGE, size: [1312, 190] });

export const ButtonsShown = entry("Spaces shown: buttons and fields", () => buttons(true), { ...LAB, size: [1428, 300] });
export const ChoicesShown = entry("Spaces shown: choices", () => choices(true), { ...LAB, size: [1312, 290] });
export const ListsShown = entry("Spaces shown: lists", () => lists(true), { ...LAB, size: [1312, 510] });
export const MenusShown = entry("Spaces shown: menu", () => menus(true), { ...LAB, size: [1428, 290] });
export const SelectsHidden = entry("Spaces hidden: a select and its list", () => selects(false), { ...LAB, size: [1312, 270] });
export const TablesShown = entry("Spaces shown: Files' list", () => tables(true), { ...LAB, size: [1312, 440] });
export const PanelsShown = entry("Spaces shown: panels and dialogs", () => panels(true), { ...LAB, size: [1312, 1040] });
export const ToolbarsShown = entry("Spaces shown: toolbars", () => toolbars(true), { ...LAB, size: [1312, 370] });
export const FeedbackShown = entry("Spaces shown: feedback", () => feedback(true), { ...LAB, size: [1312, 190] });
