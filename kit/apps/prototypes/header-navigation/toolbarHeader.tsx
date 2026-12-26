// The header in the window's toolbar, over a panel that starts under it (T545), after the owner
// (2026-12-26): "Can we have another option where the panel is not full height, and we put the header
// above it, in the toolbar, with search and/or buttons in that same bar?" It is the layout Files has.
// Settings and Messages use this one component: a way back or none, the title, buttons or none, and
// the search field or none. Nothing scrolls under it, so it has no material of its own.
//
// It is the frame's toolbar (WindowFrame's `toolbar`), 10 pt between its items as in any toolbar
// (toolbar.tsx). The window's own buttons (the sidebar's, New Message) and Back come right after the
// lights, whatever the sidebar's width (owner, 2026-12-26: "I think having some buttons aligned with the
// sidebar is weird. They should be left aligned to the window control buttons.").
//
// Centered: on the window (owner, the same day: "Then the title can be truly centered in the window.").
// The bar's content starts after the lights, so the header reaches back over their room, and out to the
// window's end edge, and each side of the title begins with the room it must leave. The two sides are
// then equally wide, as what grows here grows from no width at all; one that holds more than its half is
// as wide as what it holds. So a long title slides off center before it is cut, and the search field,
// 180 pt wide where there is room for it, narrows to 120 before the title moves.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { IconButton, Row, SearchField, Toolbar, TOOLBAR_INSET } from "@rouge-kit/components";
import type { HeaderAction } from "./actionsHeader.tsx";
import type { HeaderLook } from "./headerLook.ts";
import { PageTitle } from "./pageTitle.tsx";
import type { ToolbarLook } from "./windowShape.ts";

//
// Types.
//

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
  readonly look: HeaderLook;
  readonly toolbar: ToolbarLook;
  /** The window's own button, first after the lights. */
  readonly leading: ReactNode;
  /** Back, in one of its forms; none where there is nothing to go back to. */
  readonly way: ReactNode;
  readonly title: string;
  /** The page's own large title is in view, so the header draws none. */
  readonly isTitleInPage: boolean;
  readonly actions: readonly HeaderAction[];
  /** None when the field is in the sidebar. */
  readonly search: HeaderSearch | undefined;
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

// What the header leaves free: the lights at its start (as wide as they are, set in the component), the
// toolbar inset at its end.
const StartRoom = tiwi.view`
  shrink-0
`;

const EndRoom = tiwi.view`
  shrink-0
  w-2
`;

// Not Rows, which may be narrower than what they hold: Back and the buttons keep their room beside a
// long title.
const StartSide = tiwi.view`
  flex
  flex-row
  items-center

  ${{
    grow: `grow`,
  }}
`;

const Buttons = tiwi.view`
  flex
  flex-row
  items-center
  gap-2.5
  shrink-0
`;

const EndSide = tiwi.view`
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
  const { look, toolbar, leading, way, title, isTitleInPage, actions, search, testID } = props;
  const isCentered = toolbar.titleAt === "center";
  const lights = toolbar.height / 2 + PAST_FIRST_LIGHT;

  return (
    <Layout role="none" style={{ ml: -lights, mr: -TOOLBAR_INSET }}>
      <Toolbar label={title} testID={testID}>
        <StartSide role="none" $grow={isCentered}>
          <StartRoom role="none" style={{ w: lights }} />
          <Buttons role="none">
            {leading}
            {way}
          </Buttons>
        </StartSide>
        <PageTitle look={look} title={title} isTitleInPage={isTitleInPage} align={isCentered ? "center" : "inline"} testID={`${testID}-title`} />
        <EndSide role="none">
          <EndItems role="none">
            {actions.length === 0 ? null : (
              <Buttons role="none">
                {actions.map(({ id, label, icon }) => (
                  <IconButton key={id} icon={icon} label={label} testID={`${testID}-${id}`} />
                ))}
              </Buttons>
            )}
            {search ? (
              <SearchBox role="none">
                <SearchField variant="light" value={search.value} label={search.label} placeholder={search.placeholder} testID={`${testID}-search`} onChange={search.onChange} />
              </SearchBox>
            ) : null}
          </EndItems>
          <EndRoom role="none" />
        </EndSide>
      </Toolbar>
    </Layout>
  );
};
