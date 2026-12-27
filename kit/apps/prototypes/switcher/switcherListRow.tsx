// One line of the switcher's list: a small icon, a name, and in gray what tells it apart, the
// app's front window or a window's app.
import type { FC } from "react";
import { Pressable } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { SwitcherPicture } from "./switcherPicture.tsx";
import type { SwitchItem } from "./useSwitcher.ts";

//
// Props.
//

interface SwitcherListRowProps {
  readonly item: SwitchItem;
  readonly isSelected: boolean;
  readonly testID: string;
  readonly onPick: () => void;
}

//
// Style.
//

const Line = tiwi(Pressable)`
  flex
  flex-row
  shrink-0
  items-center
  w-[344px]
  h-8
  gap-2
  px-2
  rounded-[10px]
  corner-continuous

  ${{
    selected: `
      bg-fill-3
    `,
  }}
`;

const Name = tiwi.text`
  max-w-[180px]
  shrink-0
  text-xs
  text-primary
  truncate
`;

const Detail = tiwi.text`
  grow
  w-0
  text-xs
  text-secondary-material
  text-right
  truncate
`;

//
// Component.
//

export const SwitcherListRow: FC<SwitcherListRowProps> = props => {
  const { item, isSelected, testID, onPick } = props;

  return (
    <Line label={item.name} isSelected={isSelected} isFocusable={false} testID={testID} $selected={isSelected} onPress={onPick}>
      <SwitcherPicture icon={item.icon} size={24} mark={item.mark} />
      <Name role="none">{item.name}</Name>
      <Detail role="none">{item.detail}</Detail>
    </Line>
  );
};
