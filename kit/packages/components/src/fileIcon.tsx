// The icon of a file's kind, the same in every place that shows one (T1128), outside a list or a grid of
// the library, which take `drawnIcons`:
//
//   <FileIcon kind="pdf" size={69} />
//
// `size` is the side of the box, of which the drawing takes 832 of 1024, as `FolderIcon`'s does: the two
// stand beside each other. The drawing: design/file-icons.md.
import type { FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { drawnIcons } from "./drawn-icons.ts";
import type { FileKind } from "./file-drawing.ts";
import { PICTURE } from "./folder-drawing.ts";
import { useDrawnIcons } from "./useDrawnIcons.ts";

//
// Props.
//

export interface FileIconProps {
  /** Undefined for any other file, which is a plain sheet. */
  readonly kind: FileKind | undefined;
  /** Each side, in points. */
  readonly size: number;
  /** What it is, where nothing beside the icon says it; otherwise the icon is hidden from assistive
   *  technology. */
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
`;

const Picture = tiwi(Image)`
  absolute
`;

//
// Component.
//

export const FileIcon: FC<FileIconProps> = props => {
  const { kind, size, label, className, testID } = props;
  const tile = (size * 832) / 1024, side = tile * PICTURE;
  const picture = useDrawnIcons(tile)(drawnIcons[kind ?? "file"], false);

  return (
    <Place role={label ? "image" : "none"} aria-label={label} style={{ w: size, h: size }} className={className} testID={testID}>
      <Picture source={{ pixels: picture }} isDecorative style={{ abs: [(size - side) / 2, (size - side) / 2], w: side, h: side }} />
    </Place>
  );
};
