// The stage: the shown entry in its frame (frame.tsx), in a scroll both ways when the frame has a
// size, else filling the stage; an empty state while there is nothing to show. Its size and zoom
// come from useStage (use-stage.ts). Shared by the canvas window and the focused canvas.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Item } from "./entries.ts";
import { Frame } from "./frame.tsx";
import type { Settings } from "./state.ts";
import type { StageView } from "./use-stage.ts";

//
// Props.
//

interface StageProps {
  readonly item: Item;
  readonly settings: Settings;
  readonly version: number;
  readonly view: StageView;
}

//
// Style.
//

const StageBox = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
`;

const StageScroll = tiwi.scroll`
  grow
  min-h-0
  bg-surface-3
  scroll-bar-inset-b-[10.5px]
`;

const StageContent = tiwi.view`
  flex

  ${{
    layout: {
      padded: `
        flex-row
        p-8
      `,
      centred: `
        flex-col
        items-center
        min-w-full
      `,
      plain: "flex-row",
    },
  }}
`;

const PlainStage = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
`;

//
// Component.
//

export const Stage: FC<StageProps> = props => {
  const { item, settings, version, view } = props;
  return (
    // The stage clips: whatever an entry draws (a transform, a box wider than the window) stays
    // inside it, off the sidebar and the toolbar. An entry is a preview: a field in it that asks
    // for the focus at start does not take it, so the canvas keeps its keys (T353).
    <StageBox ref={view.box} measure ignoresAutoFocus style={{ clip: true }} onZoom={view.onZoom}>
      {view.size || view.isFit ? (
        // One scroll both ways, panned freely: a trackpad moves the frame in any direction, as a
        // design tool's canvas does. Its vertical bar ends clear of the window's rounded bottom
        // corner (16 points: kit/docs/scrolling.md). An entry sized to its content is in it too,
        // kept centred across the stage while it is narrower: one larger than the stage (a code
        // example page) would otherwise be cut by it (T159). Zoomed, it takes the room of its
        // magnified size, so the stage scrolls to each of its edges (T674).
        <StageScroll ref={view.scroll} testID="canvas-stage" horizontal vertical panning="free" onScroll={view.onScroll}>
          <StageContent
            $layout={view.sized ? "padded" : view.isFit ? "centred" : "plain"}
            style={view.glide ? { scale: view.glide.scale, off: [view.glide.x, view.glide.y], transformOrigin: "top left" } : undefined}
          >
            <Frame item={item} settings={settings} version={version} size={view.isFreeZoom ? view.freeSize : null} fitBox={view.fitBox} fitSize={view.fitSize} />
          </StageContent>
        </StageScroll>
      ) : (
        <PlainStage testID="canvas-stage">
          <Frame item={item} settings={settings} version={version} />
        </PlainStage>
      )}
    </StageBox>
  );
};
