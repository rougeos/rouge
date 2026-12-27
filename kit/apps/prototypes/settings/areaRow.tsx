// An area in the sidebar: its tile, its name in the full text color (selected or not), and, where
// the structure says so, what is inside it on a second line, so that a person scanning for
// "Dock" or "VPN" finds the room that holds it without opening it. The line is one line, written
// to fit (owner, T372: "No item should have a subtitle that takes two lines."). The selected row is
// a neutral fill; nothing changes under the pointer. The person's own account is a row like the
// others, with their picture where the tile is.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable } from "@rouge-kit/components";
import type { Area } from "./structures.ts";
import { AreaTile } from "./areaTile.tsx";
import { PersonDisc } from "./personDisc.tsx";

//
// Props.
//

interface AreaRowProps {
  readonly area: Area;
  readonly contents: string | undefined;
  /** The person's own account: their initials, drawn in place of the tile. */
  readonly initials: string | undefined;
  readonly isSelected: boolean;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Layout = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-2
  mx-2.5
  px-1.5
  rounded-md
  corner-continuous

  ${{
    height: {
      one: "h-7",
      two: `
        min-h-10
        py-1.5
      `,
    },
    selected: "bg-fill-3",
  }}
`;

const Texts = tiwi(Column)`
  grow
  shrink
`;

const Title = tiwi.text`
  text-xs
  text-primary
  truncate
`;

const Contents = tiwi.text`
  text-[11px]
  leading-[14px]
  text-secondary
  truncate
`;

//
// Component.
//

export const AreaRow: FC<AreaRowProps> = props => {
  const { area, contents, initials, isSelected, testID, onPress } = props;

  return (
    <Layout label={area.title} $height={contents != null ? "two" : "one"} $selected={isSelected} testID={testID} onPress={onPress}>
      {initials != null ? <PersonDisc initials={initials} size="tiny" /> : <AreaTile icon={area.icon} hue={area.hue} size="small" />}
      <Texts role="none">
        <Title>{area.title}</Title>
        {contents != null ? <Contents>{contents}</Contents> : null}
      </Texts>
    </Layout>
  );
};
