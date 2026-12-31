// The sign itself that the microphone is in use (D87), in the bar and on the locked screen: orange while a
// program records, gray while that is not known.
import { useContext, type FC } from "react";
import { Icon } from "@rouge-kit/components";
import { mic } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { BarIconTrialContext } from "./barIconTrial.ts";

//
// Props.
//

interface RecordingSignProps {
  readonly isKnown: boolean;
  readonly testID: string;
}

//
// Style.
//

const Pill = tiwi.view`
  flex
  items-center
  justify-center
  w-6
  h-4
  rounded-full

  ${{
    state: {
      recording: `bg-orange-500`,
      notKnown: `bg-white/28`,
    },
  }}
`;

const Glyph = tiwi(Icon)`
  w-3
  h-3
  text-white/90
`;

//
// Component.
//

export const RecordingSign: FC<RecordingSignProps> = props => {
  const { isKnown, testID } = props;
  // Preview only (T2979): the pill grows by the icons' proportion (its glyph takes
  // IconContext's size already).
  const side = useContext(BarIconTrialContext);
  const scale = side === undefined ? undefined : side / 16;
  return (
    <Pill role="none" style={scale === undefined ? undefined : { w: 24 * scale, h: 16 * scale }} $state={isKnown ? "recording" : "notKnown"} testID={testID}>
      <Glyph icon={mic} />
    </Pill>
  );
};
