// The column's place on its surface (controlCenter.tsx): always drawn, with the column in it while the edge
// is in.
import { useContext, useEffect, type FC } from "react";
import { addWindowSignalListener, SurfaceContext } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ControlColumn } from "./controlColumn.tsx";
import { useDesktopEdge } from "./useDesktopEdge.ts";

//
// Style.
//

const Place = tiwi.view`
  w-[392px]
  h-full
`;

const Content = tiwi.view`
  h-full
  enter-standard-blur
  enter-delay-40
  exit-standard-blur
`;

//
// Component.
//

export const ColumnPlace: FC = () => {
  const { isWanted, isIn, row, close, hear, goIn, keyboardLeft } = useDesktopEdge();
  const surface = useContext(SurfaceContext);
  useEffect(
    () => (surface ? addWindowSignalListener(({ kind }) => { if (kind === "blur") keyboardLeft(); }, surface) : undefined),
    [surface, keyboardLeft],
  );

  return (
    <Place role="none" appearance="dark">
      {isWanted && isIn ? (
        <Content role="none">
          <ControlColumn isTakingFocus row={row} testID="control-center" onClose={close} onKey={hear} onGoIn={goIn} />
        </Content>
      ) : null}
    </Place>
  );
};
