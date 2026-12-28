// What a window takes its height from (`<Window size={{ width, height: "content" }}>`,
// @rouge-kit/react): its children, at their own height. It takes the rest of the room it is put in,
// and what the window draws outside that room, its bar above all, is measured and added. Nothing in
// it fills.
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";

//
// Props.
//

export interface WindowFitProps {
  readonly testID?: string;
  readonly children?: ReactNode;
}

//
// Style.
//

const Room = tiwi.view`
  flex
  flex-col
  flex-1
  h-full
  min-h-0
`;

const Fit = tiwi.view`
  flex
  flex-col
  shrink-0
`;

//
// Component.
//

export const WindowFit: FC<WindowFitProps> = props => {
  const { testID, children } = props;
  return (
    <Room role="none" isWindowFitRoom testID={testID}>
      <Fit role="none" isWindowFit>
        {children}
      </Fit>
    </Room>
  );
};
