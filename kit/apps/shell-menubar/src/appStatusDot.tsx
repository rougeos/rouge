// The dot on an item of the bar for an app that wants the person's attention (T2301). It stands on the
// item's corner: its parent is `relative`.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Dot = tiwi.view`
  absolute
  -top-px
  -end-px
  w-1.5
  h-1.5
  rounded-full
  bg-danger
`;

//
// Component.
//

export const AppStatusDot: FC = () => <Dot role="none" />;
