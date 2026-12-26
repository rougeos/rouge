// The icon of an installed app, from the file that `apps.names` (@rouge-kit/system) gives for it:
//
//   <AppIcon icon={installed.icons.get(id)} size={48} standIn={<Icon icon={appWindow} size={48} />} />
//
// The file is another app's, so its pixels come from the base's confined decoder (useAppIcon.ts).
// The place has its size from the first frame, so nothing moves when the icon arrives.
import type { FC, ReactNode } from "react";
import type { Text } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { useAppIcon } from "./useAppIcon.ts";

//
// Props.
//

export interface AppIconProps {
  /** Undefined for an app with none. */
  readonly icon: AppIconFile | undefined;
  /** Each side, in points. */
  readonly size: number;
  /** The size it is decoded for, if not its own: that of a larger place that shows the same apps. The
   *  two then share one picture, which this one draws smaller. */
  readonly decodedSize?: number;
  /** Drawn in the icon's place until it is there, and for an app that has none. */
  readonly standIn: ReactNode;
  /** The app's name, where nothing beside the icon says it; otherwise the icon is hidden from
   *  assistive technology. */
  readonly label?: Text;
  readonly className?: string;
  readonly testID?: string;
}

//
// Style.
//

const Place = tiwi.view`
  relative
  shrink-0
  items-center
  justify-center
`;

const Picture = tiwi(Image)`
  absolute
  inset-0
`;

//
// Component.
//

export const AppIcon: FC<AppIconProps> = props => {
  const { icon, size, decodedSize = size, standIn, label, className, testID } = props;
  const { image } = useAppIcon(icon, decodedSize);

  return (
    <Place role={label ? "image" : "none"} aria-label={label} style={{ w: size, h: size }} className={className} testID={testID}>
      {image ? <Picture source={{ pixels: image }} isDecorative /> : standIn}
    </Place>
  );
};
