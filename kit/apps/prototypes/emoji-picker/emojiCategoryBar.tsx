// The emoji picker's categories (T616): a row of icon buttons, one for the emoji used before and
// one for each category; a press shows the category's start. The category of the selected
// emoji is the one checked, so that the bar says where the arrows have taken the selection.
// Each button's name is its tooltip and what assistive technology reads. The buttons are smaller
// than the grid's boxes: one size for both was tried (the owner, 2026-12-23: "Ok I was wrong
// about the category sizes. Revert to a smaller size.").
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { car, clock, faceSlightlySmiling, flag, hand, heart, lightbulb, pawPrint, pizza, volleyball, type Icon } from "@rouge-kit/icons";
import { IconButton, Row } from "@rouge-kit/components";
import { t, select, type Text } from "@rouge-kit/intl";
import type { SectionId } from "./rows.ts";

//
// Constants.
//

const ICONS: Record<Exclude<SectionId, "results">, Icon> = {
  recent: clock,
  smileys: faceSlightlySmiling,
  people: hand,
  nature: pawPrint,
  food: pizza,
  activities: volleyball,
  travel: car,
  objects: lightbulb,
  symbols: heart,
  flags: flag,
};

//
// Props.
//

interface EmojiCategoryBarProps {
  readonly label: Text;
  /** The sections the bar offers, in order. */
  readonly sections: readonly Exclude<SectionId, "results">[];
  /** The selected emoji's section; none while a search shows results. */
  readonly current: SectionId | undefined;
  /** At the panel's top, under the search field, or at its foot. */
  readonly place: "top" | "bottom";
  readonly testID: string;
  readonly onSelect: (section: Exclude<SectionId, "results">) => void;
}

//
// Style.
//

// The first and the last button are centered under the grid's outer columns.
const Layout = tiwi(Row)`
  items-center
  justify-between
  shrink-0
  px-3.5

  ${{
    place: {
      top: `
        h-10
        border-b
        border-line-1
      `,
      bottom: `
        h-10
        border-t
        border-line-1
      `,
    },
  }}
`;

//
// Component.
//

export const EmojiCategoryBar: FC<EmojiCategoryBarProps> = props => {
  const { label, sections, current, place, testID, onSelect } = props;

  return (
    <Layout role="toolbar" aria-label={label} $place={place}>
      {sections.map((section) => (
        <IconButton
          key={section}
          label={t`${select(section, {
            recent: "Frequently Used",
            smileys: "Smileys and Feelings",
            people: "People and Gestures",
            nature: "Animals and Nature",
            food: "Food and Drink",
            activities: "Activities",
            travel: "Travel and Places",
            objects: "Objects",
            symbols: "Symbols",
            flags: "Flags",
            other: "",
          })}`}
          icon={ICONS[section]}
          isBare
          isChecked={section === current}
          size="large"
          testID={`${testID}-${section}`}
          onPress={() => onSelect(section)}
        />
      ))}
    </Layout>
  );
};
