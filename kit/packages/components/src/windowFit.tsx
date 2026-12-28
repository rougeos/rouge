// What a window takes its height from (`<Window size={{ width, height: "content" }}>`,
// @rouge-kit/react): its children, at their own height. Put it in the window's content, around what
// is as high as it needs to be; nothing in it fills. What the window draws around its content, its
// bar above all, is measured and added.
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
    <Fit role="none" isWindowFit testID={testID}>
      {children}
    </Fit>
  );
};
