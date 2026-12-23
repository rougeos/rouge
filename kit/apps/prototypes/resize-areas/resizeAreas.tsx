// The resize areas to try and tune (T448): three of our windows over a wallpaper, each moved by
// its bar and resized wherever the compositor's rule says a press resizes it (grips.ts, a port of
// desktop/compositor/src/grips.rs), with the rule's values to change beside them and the tint
// that shows the areas. What the entry is and is not, in its first lines.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, IconButton, Row, Toolbar, ToolbarGroup, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { share } from "@rouge-kit/icons";
import { Tr, t, type Text } from "@rouge-kit/intl";
import { Poster } from "../materials/poster.tsx";
import { GripControls } from "./gripControls.tsx";
import { ResizableWindow } from "./resizableWindow.tsx";
import { useResizeAreas } from "./useResizeAreas.ts";
import { DESK_H, DESK_W, type WindowId } from "./windows.ts";

//
// Constants.
//

/** Each window's title, and whether it has a toolbar (a control at its top end, near a corner). */
const WINDOWS: Readonly<Record<WindowId, { readonly title: Text; readonly hasToolbar: boolean }>> = {
  large: { title: t`Documents`, hasToolbar: true },
  medium: { title: t`A Window`, hasToolbar: false },
  small: { title: t`Small`, hasToolbar: false },
};

/** The bar's height: the title bar's 38, or a large toolbar's 44 (windowFrame.tsx, barMetrics). */
const TITLE_BAR_H = 38;
const TOOLBAR_BAR_H = 44;

/** The page's width: the desk, the gap (Body's gap-4) and the controls (w-[280px]). */
const PAGE_W = DESK_W + 16 + 280;

//
// Props.
//

interface ResizeAreasProps {
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
`;

const Notes = tiwi(Column)`
  gap-1
`;

const Note = tiwi.text`
  whitespace-normal
  text-xs
  text-secondary
`;

const Body = tiwi(Row)`
  items-start
  gap-4
`;

const Desk = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
`;

const Hint = tiwi.text`
  p-4
  text-xs
  text-tertiary
  whitespace-normal
`;

const Controls = tiwi(Column)`
  w-[280px]
  shrink-0
`;

//
// Component.
//

export const ResizeAreas: FC<ResizeAreasProps> = props => {
  const { testID } = props;
  const { grips, hasTips, isShown, places, order, setGrips, setHasTips, reset, setIsShown, place, raise } = useResizeAreas();
  const front = order[order.length - 1];

  return (
    <Layout testID={testID} style={{ w: PAGE_W }}>
      <Notes>
        <Note><Tr>A simulation of the compositor's resize areas, in the canvas: the same rule, values and geometry decide the cursor and the resize. The pointer and its cursors are the Mac's. A press that starts just outside a window reaches its area here, as it does in the compositor.</Tr></Note>
        <Note><Tr>Not represented: how the compositor stacks other windows (here a window's area covers those behind it out to the edge of its band), and a real trackpad on the laptop.</Tr></Note>
        <Note><Tr>A window with square corners (another toolkit's app) follows the same rule with radius 0; it is not shown here.</Tr></Note>
      </Notes>
      <Body>
        <Desk testID={`${testID}-desk`} style={{ w: DESK_W, h: DESK_H }}>
          <Poster w={DESK_W} h={DESK_H} seed={5} label="" />
          {order.map((id) => (
            <ResizableWindow key={id} title={WINDOWS[id].title} rect={places[id]} grips={grips} hasTips={hasTips}
              barHeight={WINDOWS[id].hasToolbar ? TOOLBAR_BAR_H : TITLE_BAR_H} isActive={id === front} isShown={isShown} testID={`${testID}-${id}`}
              toolbar={WINDOWS[id].hasToolbar ? (
                <Toolbar label={WINDOWS[id].title}>
                  <ToolbarTitle title={WINDOWS[id].title} />
                  <ToolbarSpace />
                  <ToolbarGroup label={t`Actions`}><IconButton icon={share} label={t`Share`} /></ToolbarGroup>
                </Toolbar>
              ) : undefined}
              onPlace={(rect) => place(id, rect)} onRaise={() => raise(id)}>
              <Hint><Tr>Drag an edge or a corner.</Tr></Hint>
            </ResizableWindow>
          ))}
        </Desk>
        <Controls>
          <GripControls grips={grips} hasTips={hasTips} isShown={isShown} testID={`${testID}-controls`}
            onGrips={setGrips} onTips={setHasTips} onShown={setIsShown} onReset={reset} />
        </Controls>
      </Body>
    </Layout>
  );
};
