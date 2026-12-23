// A page's header with buttons of its own at its end, and no way back (T545): a conversation's, in
// Messages (owner, 2026-12-23: "there is a world where we will occasionally need icons inside of this
// header [...] Let's try adding two buttons to the message conversation, on the right maybe"). The
// title is centered (the owner, the same day: "I think we need to center the title for messages too,
// so that it's farther away from the toolbar").
//
// Centered as Back's name is balanced in pattern D (parentHeader.tsx): the two sides grow alike from
// the same width, the buttons at the end and, at the start, a stand-in as wide that draws nothing and
// gives its room first, so a long title slides toward the start before it is cut.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { IconButton, Row, useMetrics } from "@rouge-kit/components";
import type { Icon } from "@rouge-kit/icons";
import type { HeaderLook } from "./headerLook.ts";
import { PageHeaderBar } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";

//
// Types.
//

export interface HeaderAction {
  readonly id: string;
  readonly label: string;
  readonly icon: Icon;
}

//
// Constants.
//

/** Between two buttons, in points: with a background, the toolbar's (toolbar.tsx); without, none. */
const GAP = 10;

//
// Props.
//

interface ActionsHeaderProps {
  readonly look: HeaderLook;
  readonly title: string;
  readonly actions: readonly HeaderAction[];
  readonly testID: string;
}

//
// Style.
//

const StartSide = tiwi(Row)`
  grow
  shrink-100
`;

const StandIn = tiwi.view`
  shrink
  min-w-0
`;

// Not a Row, which may be narrower than what it holds: the buttons keep their room beside a long title.
const EndSide = tiwi.view`
  flex
  flex-row
  items-center
  justify-end
  grow
  shrink-0

  ${{
    plain: `-me-1.5`,
  }}
`;

//
// Component.
//

export const ActionsHeader: FC<ActionsHeaderProps> = props => {
  const { look, title, actions, testID } = props;
  const { height } = useMetrics(look.controlSize);
  const isPlain = look.backFill === "plain";
  const gap = isPlain ? 0 : GAP;

  return (
    <PageHeaderBar look={{ ...look, placement: "card" }} isStartPlain={false} testID={testID}>
      <StartSide role="none">
        <StandIn role="none" style={{ w: actions.length * (height + gap) - gap }} />
      </StartSide>
      <PageTitle look={look} title={title} isTitleInPage={false} align="center" testID={`${testID}-title`} />
      <EndSide role="none" $plain={isPlain} style={{ gap }}>
        {actions.map(({ id, label, icon }) => (
          <IconButton key={id} icon={icon} label={label} size={look.controlSize} isBare={isPlain} testID={`${testID}-${id}`} />
        ))}
      </EndSide>
    </PageHeaderBar>
  );
};
