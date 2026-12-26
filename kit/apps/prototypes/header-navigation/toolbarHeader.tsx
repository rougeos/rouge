// The header in the window's toolbar, over a panel that starts under it (T545), after the owner
// (2026-12-26): "Can we have another option where the panel is not full height, and we put the header
// above it, in the toolbar, with search and/or buttons in that same bar?" It is the layout Files has.
// Settings and Messages use this one component: a way back or none, the title, buttons or none, and
// the search field or none. Nothing scrolls under it, so it has no material of its own.
//
// It spans the panel, edge to edge, 10 pt between its items as in any toolbar (toolbar.tsx). A title
// with no control before it stands 16 pt in from the panel's edge, where a panel's text starts.
//
// Centered: on the panel, while it fits. The two sides of the title are equally wide, as what grows
// here grows from no width at all; one that holds more than its half is as wide as what it holds. So a
// long title slides off center before it is cut, and the search field, 180 pt wide where there is room
// for it, narrows to 120 before the title moves.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { IconButton, Row, SearchField, Toolbar } from "@rouge-kit/components";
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
// Props.
//

interface ToolbarHeaderProps {
  readonly look: HeaderLook;
  readonly toolbar: ToolbarLook;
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

// Over the panel, in the bar's place: from the window's top, as tall as the bar (set in the
// component), the toolbar inset from the window's end edge, which is the panel's.
const Layout = tiwi(Row)`
  absolute
  top-0
  inset-x-0
  items-center
  pe-2

  ${{
    start: {
      control: "",
      title: `ps-3`,
    },
  }}
`;

// Not Rows, which may be narrower than what they hold: Back and the buttons keep their room beside a
// long title.
const StartSide = tiwi.view`
  flex
  flex-row
  items-center
  grow
`;

const EndSide = tiwi.view`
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
  gap-2.5
  shrink-0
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
  const { look, toolbar, way, title, isTitleInPage, actions, search, testID } = props;
  const isCentered = toolbar.titleAt === "center";

  return (
    <Layout role="none" $start={way || isCentered ? "control" : "title"} style={{ h: toolbar.height }}>
      <Toolbar label={title} testID={testID}>
        {isCentered ? <StartSide role="none">{way}</StartSide> : way}
        <PageTitle look={look} title={title} isTitleInPage={isTitleInPage} align={isCentered ? "center" : "inline"} testID={`${testID}-title`} />
        <EndSide role="none">
          {actions.length === 0 ? null : (
            <Actions role="none">
              {actions.map(({ id, label, icon }) => (
                <IconButton key={id} icon={icon} label={label} testID={`${testID}-${id}`} />
              ))}
            </Actions>
          )}
          {search ? (
            <SearchBox role="none">
              <SearchField variant="light" value={search.value} label={search.label} placeholder={search.placeholder} testID={`${testID}-search`} onChange={search.onChange} />
            </SearchBox>
          ) : null}
        </EndSide>
      </Toolbar>
    </Layout>
  );
};
