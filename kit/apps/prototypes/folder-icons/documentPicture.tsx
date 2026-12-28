// A document's picture beside the folders (T1907): T1128's drawing for the size, in the quiet ink, or
// in the ink on the selection.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "@rouge-kit/components";
import { DOCUMENT_DRAWINGS, type DocumentKind } from "./document-drawings.ts";

//
// Props.
//

interface DocumentPictureProps {
  readonly kind: DocumentKind;
  readonly size: 16 | 96;
  /** On a selected row, the ink that reads on the accent. */
  readonly ink: "rest" | "dark" | "light";
}

//
// Style.
//

const Ink = tiwi.view`
  ${{
    ink: {
      rest: `text-secondary`,
      dark: `text-[#1a1a1a]`,
      light: `text-white`,
    },
  }}
`;

//
// Component.
//

export const DocumentPicture: FC<DocumentPictureProps> = props => {
  const { kind, size, ink } = props;
  const drawings = DOCUMENT_DRAWINGS[kind];
  return <Ink role="none" $ink={ink}><Icon icon={size === 16 ? drawings.small : drawings.large} size={size} isFilled /></Ink>;
};
