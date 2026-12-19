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
// semibold in primary ink with the subtitle 13 pt in tertiary under it, 4 pt from the title's
// baseline to the subtitle's cap height, as macOS 27 draws its own pair (measured, T166; it was
// 8); the two lines keep their 18 pt line boxes, which overlap by 4 (a tighter leading would cut
// the descenders, since `truncate` clips each line to its box), and the pair is centred on the
// controls' line, as the title alone is; `subtitleSize` is a trial ("Toolbar title: subtitle
// size (compare)"); in an inactive window the
// title turns tertiary and the subtitle stays tertiary, and the controls' ink dims to tertiary
// (icon buttons and segments to tertiary, a field's text to secondary; fills stay), as macOS dims them (toolbar-context.ts).
//
// Dragging the window by the toolbar's empty areas is the core's to provide (a region that moves
// the window when pressed and dragged, by meaning); until it exists the toolbar marks nothing.
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";
import { InToolbar } from "./toolbar-context.ts";

//
// Types.
//

/** The subtitle's size: regular, 13 pt on a 16 pt line (the default); on trial (T166), small,
 *  12 on 15 (the small controls' text), and smaller, 11 on 14. */
export type ToolbarSubtitleSize = "regular" | "small" | "smaller";

/** How the title and subtitle are spaced, on trial under macOS's lines (T212, D98; "Toolbar
 *  title: under macOS's lines (compare)"): today's (the subtitle's top margin tuned for the
 *  earlier, taller lines, so the two nearly touch), the gap restored (4 pt from the title's
 *  baseline to the subtitle's cap height, as macOS draws its pair), or the pair on its own
 *  lines (each of the two on the line it had before D98, and today's margin). */
export type ToolbarTitleSpacing = "today" | "gap" | "lines";

//
// Props.
//

export interface ToolbarProps {
  /** The toolbar's accessible name. */
  readonly label?: string;
  readonly testID?: string;
  readonly children?: ReactNode;
}

export interface ToolbarTitleProps {
  readonly title: string;
  readonly subtitle?: string;
  readonly subtitleSize?: ToolbarSubtitleSize;
  readonly spacing?: ToolbarTitleSpacing;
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
`;

// Each size's line box is the ladder's, and its top margin brings its cap height 4 pt under the
// title's baseline (T166, measured from the pixels: test/toolbar_title.py).
const Subtitle = tiwi.text`
  text-tertiary
  truncate

  ${{
    size: {
      regular: `
        text-xs
        -mt-1
      `,
      small: `
        text-[12px]
        leading-[15px]
        -mt-[3px]
      `,
      smaller: `
        text-[11px]
        leading-[14px]
        -mt-1
      `,
    },
    $defaultVariants: {
      size: "regular",
    },
  }}
`;

// The trial spacings (`spacing`), as the elements' own style, which wins over their classes; today's
// is the classes alone. The gap restored: a 2 pt top margin on the subtitle (4 on the earlier lines)
// puts its cap height as far from the title's baseline as before D98 (4.5 pt in layout; 3.5 pt of clear rows
// at scale 2, as before, measured from the pixels, T212). The pair's own lines: the line each had before D98.
const GAP_TOP = -2;
const EARLIER_LINE: Record<ToolbarSubtitleSize, number> = { regular: 18, small: 16, smaller: 16 };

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
  return (
    <InToolbar.Provider value={true}>
      <Bar role="toolbar" aria-label={label} testID={testID}>{children}</Bar>
    </InToolbar.Provider>
  );
};

/** The window's title in the toolbar, with an optional subtitle under it; it is cut before any control is. */
export const ToolbarTitle: FC<ToolbarTitleProps> = props => {
  const { title, subtitle, subtitleSize, spacing, testID } = props;
  const size = subtitleSize ?? "regular";
  const titleStyle = spacing === "lines" ? { lh: 18 } : undefined;
  const subtitleStyle = spacing === "gap" ? { mt: GAP_TOP } : spacing === "lines" ? { lh: EARLIER_LINE[size] } : undefined;
  return (
    // A group, so the title and subtitle stay together (and apart from the controls) for assistive technology.
    <TitleBlock role="group" testID={testID}>
      <Title role="heading" style={titleStyle}>{title}</Title>
      {subtitle ? <Subtitle $size={subtitleSize} style={subtitleStyle}>{subtitle}</Subtitle> : undefined}
    </TitleBlock>
  );
};

/** Flexible space: pushes what follows to the toolbar's end. */
export const ToolbarSpace: FC = () => <Space role="none" />;
