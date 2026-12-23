// A picture from a file, from bytes or from decoded pixels, fitted to its box (docs/images.md). The box comes from
// its style alone (both sides, or one side and an aspect ratio), so nothing moves when the
// picture arrives or fails; until it is ready, and when it fails, the element draws what its
// style draws, which is its placeholder and its fallback. Its children are drawn over the
// picture. Reading and decoding never run on the frame's path, and the picture is held at the
// size it is drawn at, not the file's.
import type { FC, ReactNode } from "react";
import type { DecodedImage } from "./decodedImage.ts";
import type { CompiledStyle, ImageErrorKind } from "./elements.ts";

//
// Props.
//

/** Where a picture comes from: a file by its path, the bytes of one, or pixels already decoded
 *  (`decodedImage`), which are drawn by the frame that is given them. */
export type ImageSource = { readonly path: string } | { readonly bytes: Uint8Array } | { readonly pixels: DecodedImage };

/** How a picture fits its box: whole (`contain`, the default), covering it and cropped (`cover`),
 *  stretched (`fill`), or at its own size, a pixel a point (`none`). */
export type ImageFit = "contain" | "cover" | "fill" | "none";

/** Why a picture cannot be drawn: no file at the path (`notFound`), a file that cannot be read
 *  (`unreadable`), not a format we decode (`unsupported`), a broken file of one we do
 *  (`corrupt`), over the limits (`tooLarge`). Decoded pixels fail only when given after their
 *  release (`notFound`). */
export type { ImageErrorKind };

/** Where a picture sits in its box when it does not fill it or is cropped. */
export type ImageAlign = "center" | "top" | "bottom" | "left" | "right" | "topLeft" | "topRight" | "bottomLeft" | "bottomRight";

interface ImageBaseProps {
  readonly source: ImageSource;
  readonly fit?: ImageFit;
  readonly align?: ImageAlign;
  /** The picture is on screen: its own size in pixels. */
  readonly onLoad?: (size: { readonly width: number; readonly height: number }) => void;
  /** The picture cannot be drawn: its kind, to branch on, and the text for a log. */
  readonly onError?: (error: { readonly kind: ImageErrorKind; readonly detail: string }) => void;
  readonly className?: string;
  readonly style?: CompiledStyle;
  readonly testID?: string;
  readonly children?: ReactNode;
}

/** A picture says what it shows (`label`), or says nothing to assistive technology
 *  (`isDecorative`): one of the two, never both. */
type ImageNameProps =
  | { readonly label: string; readonly isDecorative?: never }
  | { readonly isDecorative: true; readonly label?: never };

export type ImageProps = ImageBaseProps & ImageNameProps;

//
// Component.
//

export const Image: FC<ImageProps> = props => {
  const { source, fit, align, onLoad, onError, className, style, testID, children, label, isDecorative } = props;

  return (
    <image
      image={{ source, fit, align }}
      role={isDecorative ? "none" : "image"}
      aria-label={label}
      onLoad={onLoad}
      onLoadFailed={onError}
      testID={testID}
      className={className}
      style={style}
    >
      {children}
    </image>
  );
};
