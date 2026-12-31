// The header of a window (T545): its toolbar, with the title centered on the window. It holds the
// buttons that come first, the title, the buttons at the end and the search field, over a content
// that starts under it. It goes in WindowFrame's `header`, not in its `toolbar`:
//
//   <WindowFrame title={t`Settings`} layout="unified" header={
//     <WindowHeader title={page.title} startButtons={<NavigationButtons />}
//       search={<SearchField variant="light" value={query} onChange={setQuery} />}>
//       <IconButton icon={ellipsis} label={t`More`} />
//     </WindowHeader>
//   }>
//
// The first buttons come right after the window's controls, whatever the sidebar's width (owner,
// 2026-12-26: "They should be left aligned to the window control buttons. Then the title can be
// truly centered in the window."). The frame hands the controls to the header for that
// (window-context.ts, WindowControlsContext): in an app's own window only the window knows how
// wide they are. The header has one side before the title and one after it, each as far from its
// end of the window, and the two are equally wide, as what grows here grows from no width at all.
// One that holds more than its half is as wide as what it holds. So a long title slides off
// center before it is cut, and the search field, 180 pt wide where there is room for it, narrows
// to 120 before the title moves.
//
// A new title takes the old one's place with the blur cross-fade (crossFade.tsx, D214). Its box
// takes the new width at once, so that nothing beside it slides, and both titles stay about the
// same center throughout (`align`).
//
// The design's choices are each one line here: the title's type (`Title`, 13 pt semibold as the
// toolbar's own; owner, 2026-12-27: "Title size 13, like files."), the space between buttons
// (`gap-controls`, D278), the search field's widths (`SearchBox`), and how the title changes (the
// CrossFade's props).
import { tiwi } from "@rouge-kit/style";
import { useContext, type FC, type ReactNode } from "react";
import { CrossFade } from "./crossFade.tsx";
import { useOnMaterial } from "./material-context.ts";
import { Row } from "./row.tsx";
import { Toolbar } from "./toolbar.tsx";
import { WindowControlsContext } from "./window-context.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface WindowHeaderProps {
  /** What the window shows: the page's title in a window with pages. */
  readonly title: Text;
  /** The buttons right after the window's controls: `<NavigationButtons />`, or an app's first
   *  button (New Message). */
  readonly startButtons: ReactNode;
  /** The search field at the end: a `<SearchField variant="light">`. */
  readonly search: ReactNode;
  readonly testID?: string;
  /** The buttons at the end, before the search field. */
  readonly children?: ReactNode;
}

//
// Style.
//

// Not Rows, which may be narrower than what they hold: the buttons keep their room beside a long
// title.
const Side = tiwi.view`
  flex
  flex-row
  items-center
  grow
  gap-3
`;

const StartButtons = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  gap-controls
`;

const EndItems = tiwi.view`
  flex
  flex-row
  items-center
  justify-end
  grow
  gap-controls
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

  ${{
    material: `inactive:text-secondary-material`,
  }}
`;

const SearchBox = tiwi.view`
  grow
  min-w-[120px]
  max-w-[180px]
`;

//
// Component.
//

export const WindowHeader: FC<WindowHeaderProps> = props => {
  const { title, startButtons, search, testID, children } = props;
  const controls = useContext(WindowControlsContext);
  const isOnMaterial = useOnMaterial();

  return (
    <Toolbar label={title} testID={testID}>
      <Side role="none">
        {controls?.at === "start" ? controls.element : undefined}
        <StartButtons role="none">{startButtons}</StartButtons>
      </Side>
      <Title $material={isOnMaterial} role="heading" aria-label={title} testID={testID && `${testID}-title`}>
        <CrossFade align="center" resize="instant" testID={testID && `${testID}-title-text`}>{String(title)}</CrossFade>
      </Title>
      <Side role="none">
        <EndItems role="none">
          {children}
          {search === undefined ? undefined : <SearchBox role="none">{search}</SearchBox>}
        </EndItems>
        {controls?.at === "end" ? controls.element : undefined}
      </Side>
    </Toolbar>
  );
};
