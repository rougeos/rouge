// The type and the space of a document's title and text (documentTitle.tsx, documentText.tsx;
// T791). They are a page to write on, not controls, so they do not take the control scale
// (scale.ts). Each line is macOS's for its size (D98), so the caret, a line's selection and the
// line are one height, as in every field.
import { createContext, useContext } from "react";

export interface DocumentType {
  /** The title's text and line (pt). */
  readonly title: { readonly size: number; readonly line: number };
  /** The text's (pt). */
  readonly text: { readonly size: number; readonly line: number };
}

export const DOCUMENT_TYPE: DocumentType = { title: { size: 24, line: 29 }, text: { size: 15, line: 19 } };

/** Previews only, while the owner chooses the sizes (T791): the type every document inside takes. */
export const DocumentTypePreviewContext = createContext<DocumentType>(DOCUMENT_TYPE);

export function useDocumentType(): DocumentType {
  return useContext(DocumentTypePreviewContext);
}
