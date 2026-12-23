// The emoji picker's categories (T616): the emoji used before, then the catalog's categories; a
// press shows the category's start. Each button is a cell of the grid, the same box under the same
// column (the owner, 2026-12-23: "At least the emojis and their boxes and the categories should be
// the same size I think"), so there are eight, as many as a row has: people go with smileys and
// flags with symbols, which follow each other in the grid. The button of the selected emoji's
// category is the one marked, so that the bar says where the arrows have taken the selection.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { car, clock, faceSlightlySmiling, heart, lightbulb, pawPrint, pizza, volleyball, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, Pressable, Row, Tooltip } from "@rouge-kit/components";
import { t, select, type Text } from "@rouge-kit/intl";
import type { SectionId } from "./rows.ts";

//
// Types.
//

/** A button: the section it shows, and the one after it that it stands for too. */
interface Tab {
  readonly id: "recent" | "smileys" | "nature" | "food" | "activities" | "travel" | "objects" | "symbols";
  readonly icon: IconData;
  readonly also?: SectionId;
}

//
// Constants.
//

const TABS: readonly Tab[] = [
  { id: "recent", icon: clock },
  { id: "smileys", icon: faceSlightlySmiling, also: "people" },
  { id: "nature", icon: pawPrint },
  { id: "food", icon: pizza },
  { id: "activities", icon: volleyball },
  { id: "travel", icon: car },
  { id: "objects", icon: lightbulb },
  { id: "symbols", icon: heart, also: "flags" },
];

//
// Props.
//

interface EmojiCategoryBarProps {
  readonly label: Text;
  /** Offers the emoji used before: there are some. */
  readonly hasRecent: boolean;
  /** The selected emoji's section; none while a search shows results. */
  readonly current: SectionId | undefined;
  /** At the panel's top, under the search field, or at its foot. */
  readonly place: "top" | "bottom";
  readonly testID: string;
  readonly onSelect: (section: Tab["id"]) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink-0
  h-12
  px-2

  ${{
    place: {
      top: `
        border-b
        border-line-1
      `,
      bottom: `
        border-t
        border-line-1
      `,
    },
  }}
`;

const Button = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  justify-center
  shrink-0
  w-10
  h-10
  rounded-md
  corner-continuous
  text-primary
  active:bg-fill-4

  ${{
    selected: `bg-fill-3`,
  }}
`;

//
// Component.
//

export const EmojiCategoryBar: FC<EmojiCategoryBarProps> = props => {
  const { label, hasRecent, current, place, testID, onSelect } = props;

  return (
    <Layout role="toolbar" aria-label={label} $place={place}>
      {TABS.filter((tab) => hasRecent || tab.id !== "recent").map((tab) => {
        const { id } = tab;
        const name = t`${select(id, {
          recent: "Frequently Used",
          smileys: "Smileys and People",
          nature: "Animals and Nature",
          food: "Food and Drink",
          activities: "Activities",
          travel: "Travel and Places",
          objects: "Objects",
          symbols: "Symbols and Flags",
          other: "",
        })}`;
        const isCurrent = current !== undefined && (current === id || current === tab.also);
        return (
          <Tooltip key={id} label={name} side={place === "bottom" ? "top" : "bottom"}>
            <Button label={name} isPressed={isCurrent} testID={`${testID}-${id}`} $selected={isCurrent} onPress={() => onSelect(id)}>
              <Icon icon={tab.icon} size={28} stroke={1.5} />
            </Button>
          </Tooltip>
        );
      })}
    </Layout>
  );
};
