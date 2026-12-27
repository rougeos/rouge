// A select and its open list for the spacing review (T454): the library's own trigger, and a still
// copy of the list (menuList.tsx) laid over it as select.tsx places it, the chosen row's label on
// the trigger's. Today a row has a menu's sides and corner at every size; matched, it has its
// trigger's. With the spaces shown, a line along the trigger's own edge is drawn over the row.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Icon, Row, Select, useMetrics, type ControlSize } from "@rouge-kit/components";
import { check } from "@rouge-kit/icons";
import { MEASURES, SideContext, SpacesShownContext } from "./measures.ts";

//
// Constants.
//

const OPTIONS = [
  { value: "name", label: t`Name` },
  { value: "date", label: t`Date` },
  { value: "size", label: t`Size` },
];

const CHOSEN = "date";
const ABOVE = OPTIONS.findIndex(option => option.value === CHOSEN);

const WIDTH = 140;
/** From the list's outer edge to a row: the hairline, and 4 pt. */
const EDGE = 0.5 + 4;

//
// Props.
//

interface CopySelectProps {
  readonly size: ControlSize;
}

//
// Style.
//

const Box = tiwi(Row)`
  relative
`;

const Surface = tiwi(Column)`
  absolute
  py-1
  rounded-xl
  corner-continuous
  bg-material
  backdrop-material
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const Item = tiwi(Row)`
  items-center
  justify-between
  mx-1
  corner-continuous
  text-primary

  ${{
    highlighted: "bg-fill-2",
  }}
`;

const Label = tiwi.text`
  shrink-0
`;

const Mark = tiwi(Row)`
  shrink-0
  text-secondary
`;

const Edge = tiwi.view`
  absolute
  inset-0
  corner-continuous
  border
  border-[#f97316]
`;

//
// Component.
//

export const CopySelect: FC<CopySelectProps> = props => {
  const { size } = props;
  const m = useMetrics(size);
  const isMatched = useContext(SideContext) !== "today";
  const isShown = useContext(SpacesShownContext) !== "hidden";
  const side = isMatched ? m.pad : MEASURES.today.menuSide;
  const corner = isMatched ? m.radius : MEASURES.today.menuCorner;
  const over = EDGE + side - m.pad;
  const text = { size: m.text, lh: m.line };
  const lower = m.lower > 0 ? { pt: m.lower * 2 } : { pb: -m.lower * 2 };
  return (
    <Box>
      <Select label={t`Sort by`} options={OPTIONS} defaultValue={CHOSEN} size={size} width={WIDTH} />
      <Surface role="none" style={{ abs: [-over, -(EDGE + ABOVE * m.height), null, null], w: WIDTH + 2 * over }}>
        {OPTIONS.map(option => (
          <Item key={option.value} $highlighted={option.value === CHOSEN} style={{ ...text, h: m.height, pl: side, pr: side, radius: corner }}>
            <Label style={lower}>{option.label}</Label>
            {option.value === CHOSEN ? <Mark><Icon icon={check} size={m.icon} stroke={1.75} /></Mark> : undefined}
          </Item>
        ))}
      </Surface>
      {isShown ? <Edge role="none" style={{ radius: m.radius }} /> : undefined}
    </Box>
  );
};
