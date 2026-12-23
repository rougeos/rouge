// A window's toolbar for the faint text comparison (T862): the library's bar with copies of what it
// draws faint, the subtitle, the dimmed title and icons of an inactive window (toolbar.tsx,
// joinedMember.tsx) and a disabled button (its fade), in the look given.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Icon, Row, Toolbar, ToolbarSpace } from "@rouge-kit/components";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import type { FaintLook } from "./faint-look.ts";

//
// Props.
//

interface FaintToolbarProps {
  readonly title: Text;
  readonly subtitle: Text;
  readonly look: FaintLook;
  /** The controls at the end. */
  readonly children?: ReactNode;
}

//
// Style.
//

const Buttons = tiwi(Row)`
  shrink-0
  rounded-lg
  corner-continuous
  bg-material-control
  shadow-material-control
`;

const Button = tiwi(Row)`
  items-center
  justify-center
  size-7
  text-primary

  ${{
    look: {
      today: "inactive:text-tertiary",
      proposed: "inactive:text-secondary",
    },
    fade: {
      today: "opacity-disabled",
      proposed: "opacity-40",
    },
  }}
`;

const Joint = tiwi.view`
  w-px
  h-4
  self-center
  bg-line-1
`;

const Titles = tiwi(Column)`
  justify-center
  min-w-0
  shrink
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
  truncate

  ${{
    look: {
      today: "inactive:text-tertiary",
      proposed: "inactive:text-secondary",
    },
  }}
`;

const Subtitle = tiwi.text`
  text-[11px]
  leading-[14px]
  -mt-[2px]
  truncate

  ${{
    look: {
      today: "text-tertiary",
      proposed: "text-secondary",
    },
  }}
`;

//
// Component.
//

export const FaintToolbar: FC<FaintToolbarProps> = props => {
  const { title, subtitle, look, children } = props;
  return (
    <Toolbar label={title}>
      <Buttons role="group" aria-label={t`Navigation`}>
        <Button $look={look}><Icon icon={chevronLeft} size={16} /></Button>
        <Joint role="none" />
        <Button $look={look} $fade={look}><Icon icon={chevronRight} size={16} /></Button>
      </Buttons>
      <Titles role="group">
        <Title $look={look}>{title}</Title>
        <Subtitle $look={look}>{subtitle}</Subtitle>
      </Titles>
      <ToolbarSpace />
      {children}
    </Toolbar>
  );
};
