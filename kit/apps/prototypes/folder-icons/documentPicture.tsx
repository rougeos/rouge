// A document's picture beside the folders (T1907): T1128's drawing for the size, in the quiet ink, or
// in the ink on the selection.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "@rouge-kit/components";
import { DOCUMENT_DRAWINGS, type DocumentKind } from "./document-drawings.ts";
import type { Accent } from "./folder-choices.ts";

//
// Props.
//

interface DocumentPictureProps {
  readonly kind: DocumentKind;
  readonly size: 16 | 96;
  /** The selection it is on; none without it. */
  readonly ground: Accent | "none";
}

//
// Style.
//

const Ink = tiwi.view`
  ${{
    ground: {
      none: `text-secondary`,
      yellow: `text-accent-ink`,
      blue: `text-white`,
    },
  }}
`;

//
// Component.
//

export const DocumentPicture: FC<DocumentPictureProps> = props => {
  const { kind, size, ground } = props;
  const drawings = DOCUMENT_DRAWINGS[kind];
  return <Ink role="none" $ground={ground}><Icon icon={size === 16 ? drawings.small : drawings.large} size={size} isFilled /></Ink>;
};
