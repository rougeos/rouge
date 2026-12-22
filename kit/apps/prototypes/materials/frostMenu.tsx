// The frost round's popup menu (T061): a menu open over a picture, drawn as the Menu component
// draws its popup (menuList.tsx: radius 12, a hairline, shadow-menu, 24 pt rows inset 4 pt, the
// shortcut in tertiary), with the material it is given in place of frosted-2.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { Poster } from "./poster.tsx";
import { SCENE_H, SCENE_W } from "./frostScene.tsx";

//
// Types.
//

interface MenuLine {
  readonly label: Text;
  readonly shortcut: string | undefined;
  readonly isHighlighted?: boolean;
  readonly isDisabled?: boolean;
}

//
// Constants.
//

const SEPARATOR = undefined;
const LINES: (MenuLine | undefined)[] = [
  { label: t`New Folder`, shortcut: "⇧⌘N" },
  { label: t`Rename`, shortcut: undefined, isHighlighted: true },
  { label: t`Duplicate`, shortcut: "⌘D" },
  SEPARATOR,
  { label: t`Copy Link`, shortcut: "⌥⌘C" },
  { label: t`Export…`, shortcut: undefined },
  { label: t`Print…`, shortcut: "⌘P", isDisabled: true },
  SEPARATOR,
  { label: t`Move to Trash`, shortcut: "⌘⌫" },
];

//
// Props.
//

interface FrostMenuProps {
  readonly paint: Record<string, unknown>;
}

//
// Style.
//

const Surface = tiwi(Column)`
  py-1
  w-56
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const GroupLabel = tiwi.text`
  h-6
  ps-3.5
  text-[13px]
  text-tertiary
`;

const Line = tiwi(Row)`
  items-center
  h-6
  mx-1
  ps-2.5
  pe-2.5
  rounded-lg
  corner-continuous

  ${{
    highlighted: "bg-fill-2",
    disabled: "opacity-disabled",
  }}
`;

const Label = tiwi.text`
  shrink-0
  text-[13px]
  text-primary
`;

const Spacer = tiwi.view`
  grow
`;

const Shortcut = tiwi.text`
  ms-8
  shrink-0
  text-[13px]
  text-tertiary
`;

const Separator = tiwi.view`
  h-[0.5px]
  mx-3.5
  my-1
  bg-line-1
`;

//
// Component.
//

export const FrostMenu: FC<FrostMenuProps> = props => {
  const { paint } = props;

  return (
    <>
      <Poster w={SCENE_W} h={SCENE_H} seed={3} label="Weekend" />
      <view style={{ abs: [176, 22] }}>
        <Surface testID="frost-menu" style={paint}>
          <GroupLabel><Tr>Selection</Tr></GroupLabel>
          {LINES.map((line, i) => line === SEPARATOR ? <Separator key={i} /> : (
            <Line key={i} $highlighted={line.isHighlighted} $disabled={line.isDisabled}>
              <Label>{line.label}</Label>
              <Spacer />
              {line.shortcut === undefined ? null : <Shortcut>{line.shortcut}</Shortcut>}
            </Line>
          ))}
        </Surface>
      </view>
    </>
  );
};
