// A list of two lines for the spacing comparison (T454): a copy of the library's list rows with a
// picture (list.tsx: the disc, the title and subtitle, the time at the end of the title's line)
// under a header as the Tasks app draws its lists (taskList.tsx), in a card. Its spacing comes
// from the set in use (spacing-sets.ts): the rows' inset and padding, the picture to the text, the
// accessory's lead and the list's ends. The rows' height (52 with a picture) is the library's.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { useSpacing } from "./spacing-sets.ts";

//
// Constants.
//

const PEOPLE = [
  { key: "p1", initials: "DL", title: t`Design lead`, subtitle: t`The toolbar's gaps look right to me now`, time: t`9:24` },
  { key: "p2", initials: "RV", title: t`Reviewer`, subtitle: t`Two comments on the dialog's padding`, time: t`9:02` },
  { key: "p3", initials: "BM", title: t`Build machine`, subtitle: t`All checks passed on the branch`, time: t`Yesterday` },
  { key: "p4", initials: "QA", title: t`Test lab`, subtitle: t`The picture of the menu is attached`, time: t`Yesterday` },
  { key: "p5", initials: "OP", title: t`Operations`, subtitle: t`The weekly report is ready to read`, time: t`Monday` },
];

const SELECTED = "p2";

//
// Style.
//

const Card = tiwi(Column)`
  w-[360px]
  rounded-window-card
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-1
  overflow-hidden
`;

const Header = tiwi(Row)`
  items-end
  h-[28px]
`;

const HeaderText = tiwi.text`
  text-xs
  font-semibold
  text-tertiary
`;

const Rows = tiwi(Column)`
  w-full
`;

const RowOuter = tiwi(Row)`
  h-[52px]
`;

const Line = tiwi(Row)`
  items-center
  grow
  min-w-0
  h-full
  rounded-md
  corner-continuous
  text-primary

  ${{
    selected: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

const AvatarCell = tiwi(Row)`
  items-center
  justify-center
  h-full
  shrink-0
`;

const Disc = tiwi(Row)`
  items-center
  justify-center
  w-8
  h-8
  rounded-full
  bg-fill-4
`;

const Initials = tiwi.text`
  font-semibold
  text-[12px]
  leading-[15px]
  text-secondary

  ${{
    selected: "text-primary",
  }}
`;

const Texts = tiwi(Column)`
  justify-center
  w-0
  grow
  min-w-0
`;

const TextLine = tiwi(Row)`
  items-center
  w-full
  min-w-0
`;

const Title = tiwi.text`
  grow
  w-0
  min-w-0
  truncate
`;

const Accessory = tiwi.text`
  shrink-0
  text-[12px]
  leading-[15px]
  text-secondary

  ${{
    selected: "text-accent-ink",
  }}
`;

const Subtitle = tiwi.text`
  w-full
  min-w-0
  truncate
  text-[12px]
  leading-[15px]
  text-secondary

  ${{
    selected: "text-accent-ink",
  }}
`;

//
// Component.
//

export const SpacingList: FC = () => {
  const s = useSpacing();
  return (
    <Card role="list" aria-label={t`Messages`}>
      <Header style={{ pl: s.rowInset + s.rowPad, pr: s.rowInset + s.rowPad, pb: s.listEnds }}>
        <HeaderText><Tr>Today</Tr></HeaderText>
      </Header>
      <Rows style={{ pb: s.listEnds }}>
        {PEOPLE.map(p => {
          const isSelected = p.key === SELECTED;
          return (
            <RowOuter key={p.key} role="listitem" style={{ pl: s.rowInset, pr: s.rowInset }}>
              <Line $selected={isSelected} style={{ pl: s.rowPad, pr: s.rowPad }}>
                <AvatarCell style={{ mr: s.mediaGap }}><Disc><Initials $selected={isSelected}>{p.initials}</Initials></Disc></AvatarCell>
                <Texts>
                  <TextLine>
                    <Title>{p.title}</Title>
                    <Accessory $selected={isSelected} style={{ ml: s.accessoryGap }}>{p.time}</Accessory>
                  </TextLine>
                  <Subtitle $selected={isSelected}>{p.subtitle}</Subtitle>
                </Texts>
              </Line>
            </RowOuter>
          );
        })}
      </Rows>
    </Card>
  );
};
