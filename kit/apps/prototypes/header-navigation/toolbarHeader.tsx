// The header of a window with pages (T545): the window's toolbar, over a content panel that starts under
// it, as in Files (owner, 2026-12-27: "Let's go for the toolbar option. Title centered, with search.
// Title size 13, like files."). Settings and Messages use this one component: the buttons that come
// first, the title, the buttons at the end and the search field. Nothing scrolls under it.
//
// It is the frame's toolbar (WindowFrame's `toolbar`). The first buttons come right after the lights,
// whatever the sidebar's width (owner, 2026-12-26: "They should be left aligned to the window control
// buttons. Then the title can be truly centered in the window.").
//
// The title is centered on the window. The bar's content starts after the lights, so the header reaches
// back over their room, and out to the window's end edge, and each side of the title begins with the
// room it must leave. The two sides are then equally wide, as what grows here grows from no width at
// all; one that holds more than its half is as wide as what it holds. So a long title slides off center
// before it is cut, and the search field, 180 pt wide where there is room for it, narrows to 120 before
// the title moves.
//
// A new page's title takes the old one's place with the library's blur cross-fade (CrossFade, D214). Its
// box takes the new width at once, so that nothing beside it slides, and both titles stay about the same
// center throughout (align).
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { barMetrics, CrossFade, IconButton, Row, SearchField, Toolbar, TOOLBAR_INSET, useMetrics } from "@rouge-kit/components";
import type { Icon } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";

//
// Types.
//

/** A button at the header's end. In this round they are examples, and do nothing. */
export interface HeaderAction {
  readonly id: string;
  readonly label: Text;
  readonly icon: Icon;
}

/** The search field in the bar: the window's text and what to do with a change of it. */
export interface HeaderSearch {
  readonly label: string;
  readonly placeholder: string;
  readonly value: string;
  readonly onChange: (value: string) => void;
}

//
// Constants.
//

/** Where the frame starts the toolbar's content, past the first light's center, in points: the lights
 *  and the bar's gap (windowFrame.tsx). */
const PAST_FIRST_LIGHT = 58;

//
// Props.
//

interface ToolbarHeaderProps {
  readonly title: string;
  /** The buttons right after the window's lights: Back and Forward, or the app's first button. */
  readonly leading: ReactNode;
  readonly actions: readonly HeaderAction[];
  readonly search: HeaderSearch;
  /** Between two buttons, in points. */
  readonly buttonGap: number;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  grow
  h-full
`;

// Not Rows, which may be narrower than what they hold: the buttons keep their room beside a long title.
const Side = tiwi.view`
  flex
  flex-row
  items-center
  grow
`;

const EndItems = tiwi.view`
  flex
  flex-row
  items-center
  justify-end
  gap-2.5
  grow
`;

const Actions = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
`;

// What the header leaves free: the lights at its start (as wide as they are, set in the component), the
// toolbar inset at its end.
const StartRoom = tiwi.view`
  shrink-0
`;

const EndRoom = tiwi.view`
  shrink-0
  w-2
`;

// As the toolbar's own title (toolbar.tsx).
const Title = tiwi(Row)`
  items-center
  justify-center
  shrink
  text-xs
  font-semibold
  text-primary
  inactive:text-secondary
`;

// At most as wide as Files' own.
const SearchBox = tiwi.view`
  grow
  min-w-[120px]
  max-w-[180px]
`;

//
// Component.
//

export const ToolbarHeader: FC<ToolbarHeaderProps> = props => {
  const { title, leading, actions, search, buttonGap, testID } = props;
  const lights = barMetrics(useMetrics("large").height).lightCentre + PAST_FIRST_LIGHT;

  return (
    <Layout role="none" style={{ ml: -lights, mr: -TOOLBAR_INSET }}>
      <Toolbar label={title} testID={testID}>
        <Side role="none">
          <StartRoom role="none" style={{ w: lights }} />
          {leading}
        </Side>
        <Title role="heading" aria-label={title} testID={`${testID}-title`}>
          <CrossFade align="center" resize="instant" testID={`${testID}-title-text`}>{title}</CrossFade>
        </Title>
        <Side role="none">
          <EndItems role="none">
            <Actions role="none" style={{ gap: buttonGap }}>
              {actions.map(({ id, label, icon }) => <IconButton key={id} icon={icon} label={label} testID={`${testID}-${id}`} />)}
            </Actions>
            <SearchBox role="none">
              <SearchField variant="light" value={search.value} label={search.label} placeholder={search.placeholder} testID={`${testID}-search`} onChange={search.onChange} />
            </SearchBox>
          </EndItems>
          <EndRoom role="none" />
        </Side>
      </Toolbar>
    </Layout>
  );
};
