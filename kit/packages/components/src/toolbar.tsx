// The toolbar, in the window frame's toolbar area (WindowFrame's `toolbar`): a row of groups of
// controls, a title with an optional subtitle, and flexible space between them.
//
//   <WindowFrame title="Documents" toolbar={
//     <Toolbar label="Documents">
//       <JoinedButtons label="Navigation">…icon buttons…</JoinedButtons>
//       <ToolbarTitle title="Documents" subtitle="12 Items" />
//       <ToolbarSpace />
//       <SegmentedControl … />
//       <SearchField … />
//     </Toolbar>
//   } />
//
// Controls in a toolbar that are given no size are large, 28 pt, the sidebar rows' height (the
// owner, 2026-12-16; scale.ts, TOOLBAR_SIZE), or the size the window frame gives its toolbar
// (WindowFrame's `toolbarSize`; "Toolbar: control size (compare)" shows regular). The frame's bar
// is as tall as the controls plus 8 above and below, the 8 the last control keeps from the
// window's end edge (owner, 2026-12-18, T126; window-context.ts, TOOLBAR_INSET).
// Icon buttons in a toolbar carry the standard button's fill, as classic macOS toolbars gave their
// buttons a shape (owner, 2026-12-15); `bare` keeps the fill-less look for comparison. Ours, to
// judge in the canvas: 10 pt between items; the title 13 pt
// semibold in primary ink with the subtitle 11 pt on a 14 pt line in tertiary under it, 6 pt from
// the title's baseline to the subtitle's cap height (the owner's choices of 2026-12-21, T212, and
// 2026-12-23, T667; measured from the pixels, test/toolbar_title.py); the
// pair is centred on the controls' line, as the title alone is; in an inactive window the
// title turns tertiary and the subtitle stays tertiary, and the controls' ink dims to tertiary
// (icon buttons and segments to tertiary, a field's text to secondary; fills stay), as macOS dims them (toolbar-context.ts).
//
// Dragging the window by the toolbar's empty areas is the core's to provide (a region that moves
// the window when pressed and dragged, by meaning); until it exists the toolbar marks nothing.
import { tiwi } from "@rouge-kit/style";
import { useContext, type FC, type ReactNode } from "react";
import { ControlSizeContext, ToolbarSizeContext } from "./scale.ts";
import { InToolbar } from "./toolbar-context.ts";
import type { Text } from "@rouge-kit/intl";
import { TitleTrialContext, trialSpace } from "./title-trial.ts";

//
// Props.
//

export interface ToolbarProps {
  /** The toolbar's accessible name. */
  readonly label?: Text;
  readonly testID?: string;
  readonly children?: ReactNode;
}

export interface ToolbarTitleProps {
  readonly title: Text;
  readonly subtitle?: Text;
  readonly testID?: string;
}

//
// Style.
//

const Bar = tiwi.view`
  flex
  flex-row
  items-center
  gap-2.5
  grow
  min-w-0
  h-full
`;

const TitleBlock = tiwi.view`
  flex
  flex-col
  justify-center
  min-w-0
  shrink
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
  truncate
  inactive:text-tertiary

  ${{
    trial: {
      size13: "text-[13px] leading-[16px]",
      size14: "text-[14px] leading-[17px]",
      size15: "text-[15px] leading-[18px]",
    },
  }}
`;

// 11 pt on a 14 pt line, which puts its cap height 6 pt under the title's baseline.
const Subtitle = tiwi.text`
  text-[11px]
  leading-[14px]
  text-tertiary
  truncate

  ${{
    trial: {
      size11: "text-[11px] leading-[14px]",
      size12: "text-[12px] leading-[16px]",
    },
  }}
`;

const Space = tiwi.view`
  grow
  min-w-0
`;

//
// Component.
//

/** The toolbar's row: groups, a title, spaces and fields, 10 pt apart. */
export const Toolbar: FC<ToolbarProps> = props => {
  const { label, testID, children } = props;
  const size = useContext(ToolbarSizeContext);
  return (
    <InToolbar.Provider value={true}>
      <ControlSizeContext.Provider value={size}>
        <Bar role="toolbar" aria-label={label} testID={testID}>{children}</Bar>
      </ControlSizeContext.Provider>
    </InToolbar.Provider>
  );
};

/** The window's title in the toolbar, with an optional subtitle under it; it is cut before any control is. */
export const ToolbarTitle: FC<ToolbarTitleProps> = props => {
  const { title, subtitle, testID } = props;
  // T1611's compare only.
  const trial = useContext(TitleTrialContext);
  return (
    // A group, so the title and subtitle stay together (and apart from the controls) for assistive technology.
    <TitleBlock role="group" testID={testID}>
      <Title $trial={trial && `size${trial.size}`} role="heading">{title}</Title>
      {subtitle ? <Subtitle $trial={trial && `size${trial.subtitle}`} style={trial && { mt: trialSpace(trial) }}>{subtitle}</Subtitle> : undefined}
    </TitleBlock>
  );
};

/** Flexible space: pushes what follows to the toolbar's end. */
export const ToolbarSpace: FC = () => <Space role="none" />;
