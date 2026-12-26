// The top corner of a window, four times its size (T828): the light line inside the edge follows
// the curve, and the bar's color, the controls and their places can be compared between one of our
// own windows and one under the desktop's bar. Both are the library's WindowFrame.
import type { FC } from "react";
import { Toolbar, ToolbarTitle, WindowFrame } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface CornerCloseUpProps {
  readonly isDark: boolean;
  /** One of our own windows; else one under the desktop's title bar. */
  readonly isOurs: boolean;
  /** The other app's bar is as our own windows' with a toolbar: 44 high, the title beside the
   *  controls. Else as our windows' with a title alone: 38 high, the title centered. */
  readonly isBarAsOurs: boolean;
  readonly testID: string;
}

//
// Style.
//

const Glass = tiwi.view`
  relative
  w-[268px]
  h-[156px]
  overflow-hidden
  rounded-lg
  corner-continuous
  bg-[#7f8ea3]
`;

// It grows from its center: a window of 300 by 200 has its corner 450 and 300 further out at four
// times its size, so this puts the corner 24 in from the glass's.
const Enlarged = tiwi.view`
  absolute
  top-[324px]
  left-[474px]
  scale-400
`;

//
// Component.
//

export const CornerCloseUp: FC<CornerCloseUpProps> = props => {
  const { isDark, isOurs, isBarAsOurs, testID } = props;
  const title = isOurs ? t`Our own window` : t`Another maker's app`;

  return (
    <Glass appearance={isDark ? "dark" : "light"} testID={testID}>
      <Enlarged>
        <WindowFrame title={title} layout="unified" width={300} height={200}
          toolbar={isOurs || isBarAsOurs ? <Toolbar label={title}><ToolbarTitle title={title} /></Toolbar> : undefined} />
      </Enlarged>
    </Glass>
  );
};
