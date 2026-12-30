// Video: the picture of a file that `useVideo` opened, whole and in its proportions in the middle of
// its box, with black around it (docs/video.md). It draws no control and takes no input: what an app
// puts around it does.
import type { FC } from "react";
import { t, type Text } from "@rouge-kit/intl";
import type { CompiledStyle } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { VideoController } from "./useVideo.ts";

//
// Props.
//

export interface VideoProps {
  readonly video: VideoController;
  /** The accessible name. Default "Video". */
  readonly label?: Text;
  /** By default it fills its parent (`w-full h-full`): put it in a box of the size wanted. */
  readonly className?: string;
  /** Inline style, merged after `className` (the same properties). */
  readonly style?: CompiledStyle;
  readonly testID?: string;
}

//
// Style.
//

const Frame = tiwi.view`
  w-full
  h-full
  overflow-hidden
  bg-black
`;

//
// Component.
//

export const Video: FC<VideoProps> = props => {
  const { video, label = t`Video`, className, style, testID } = props;

  return (
    <Frame role="image" aria-label={label} testID={testID} className={className} style={style}>
      {video.source ? <surface source={video.source} style={{ w: "full", h: "full" }} /> : undefined}
    </Frame>
  );
};
