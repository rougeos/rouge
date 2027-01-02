// One result of a search: what it is, where it lives (and the other name it was found by), and what
// it holds now. Pressing it goes there. Where a result's switch or choice can be changed (the second
// way of the entry "Settings: search, what pressing a result does"), the control stands at its end
// and the rest of the row goes there.
import { useLayoutEffect, useRef, type FC, type ReactNode } from "react";
import { chevronRight, type Icon as IconData } from "@rouge-kit/icons";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Icon, Pressable, Row } from "@rouge-kit/components";
import type { Hue } from "./catalog.ts";
import { AreaTile } from "./areaTile.tsx";

//
// Props.
//

interface SearchResultRowProps {
  readonly title: string;
  readonly where: string;
  readonly icon: IconData;
  readonly hue: Hue;
  /** What it is set to, in words; none beside a control. */
  readonly value: string | undefined;
  /** The one that Return opens. */
  readonly isSelected: boolean;
  readonly testID: string;
  readonly onPress: () => void;
  /** Its switch or choice, changed here. */
  readonly children?: ReactNode;
}

//
// Style.
//

const Line = tiwi(Row)`
  items-center
  gap-2
  w-full
  rounded-lg
  corner-continuous

  ${{
    selected: "bg-fill-2",
  }}
`;

const Goes = tiwi(Pressable)`
  flex
  flex-row
  grow
  shrink
  min-w-0
  items-center
  gap-2.5
  px-2
  py-1.5
  rounded-lg
  corner-continuous
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
  ring-inset
`;

const Texts = tiwi(Column)`
  grow
  shrink
  min-w-0
`;

const Title = tiwi.text`
  text-xs
  text-primary
  truncate
`;

const Where = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate
`;

const Value = tiwi.text`
  shrink-0
  max-w-1/2
  text-xs
  text-secondary
  truncate
`;

const Chevron = tiwi.view`
  shrink-0
  text-secondary
`;

const Control = tiwi(Row)`
  shrink-0
  items-center
  pr-2
`;

//
// Component.
//

export const SearchResultRow: FC<SearchResultRowProps> = props => {
  const { title, where, icon, hue, value, isSelected, testID, onPress, children } = props;
  const line = useRef<HostNode>(null);

  // The arrows bring the one they reach into view.
  useLayoutEffect(() => {
    if (isSelected && line.current) {
      native.reveal(line.current);
    }
  }, [isSelected]);

  return (
    <Line ref={line} role="listitem" $selected={isSelected}>
      <Goes label={title} description={value === undefined ? where : `${where}, ${value}`} isSelected={isSelected} testID={testID} onPress={onPress}>
        <AreaTile icon={icon} hue={hue} size="medium" />
        <Texts role="none">
          <Title>{title}</Title>
          <Where>{where}</Where>
        </Texts>
        {value !== undefined ? <Value>{value}</Value> : null}
        {children === undefined ? <Chevron role="none"><Icon icon={chevronRight} size={14} /></Chevron> : null}
      </Goes>
      {children !== undefined ? <Control role="none">{children}</Control> : null}
    </Line>
  );
};
