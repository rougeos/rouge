// How many places of one width fit side by side in the element it is put in, told as that changes.
//
// No event says that an element's width changed, but a template list says which of its rows are in
// view, from its layout alone. So this is a list as tall as the element is wide (`aspect-square`),
// of empty rows as tall as a place is wide, in a frame of no height: the rows it has in view are the
// places that fit. It draws nothing, takes no room, and costs nothing until the count changes.
//
// It answers after the frame that a new width is first laid out in, so a grid follows its window a
// frame or two late. That goes when the core lays out the grid's lines itself.
import { useCallback, useRef, type FC } from "react";
import { TemplateList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Mark {
  readonly key: string;
}

//
// Constants.
//

const MARKS: readonly Mark[] = Array.from({ length: 256 }, (_, i) => ({ key: `m${i}` }));

//
// Props.
//

interface FitCountProps {
  /** A place's width, in points. Fixed for the element's life. */
  readonly width: number;
  readonly onChange: (count: number) => void;
}

//
// Style.
//

const Frame = tiwi.view`
  absolute
  top-0
  start-0
  end-0
  h-0
  flex
  flex-col
  overflow-hidden
`;

// A point wider than the element: places that fit exactly are then followed by the start of one
// more, as those that leave some room are, and the count is always the rows in view but the last.
const Ruler = tiwi(TemplateList<Mark>)`
  -me-px
  shrink-0
  aspect-square
`;

const Place = tiwi.view`
  w-full
`;

//
// Component.
//

export const FitCount: FC<FitCountProps> = props => {
  const { width, onChange } = props;
  const change = useRef(onChange);
  change.current = onChange;
  const onVisibleRange = useCallback((_first: number, last: number) => change.current(Math.max(1, last - 1)), []);

  return (
    // The ruler reaches far past the frame and is not drawn there: a viewport, so that the
    // pictures' overflow check does not judge it (test/checks.mjs). A group, because a test id
    // on a node of role none does not reach the tree.
    <Frame role="group" testID="viewport-fit">
      <Ruler items={MARKS} keyField="key" rowHeight={width} hasScrollBar={false} onVisibleRange={onVisibleRange}
        row={() => <Place role="none" style={{ h: width }} />} />
    </Frame>
  );
};
