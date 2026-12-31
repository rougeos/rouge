import { controller } from "@rouge-kit/react";
import type { OpenPDF } from "../useDocument.ts";

export interface PreviewPage {
  readonly bytes: Uint8Array;
  readonly width: number;
  readonly height: number;
}

export type PreviewDocument =
  | { readonly name: string; readonly kind: "image"; readonly picture: PreviewPage }
  | { readonly name: string; readonly kind: "pdf"; readonly opening: OpenPDF };

// T675 error words only. The decoder's own detail may contain file data.
export type PreviewController =
  | { readonly document: PreviewDocument }
  | { readonly document: undefined; readonly name?: string; readonly error?: undefined }
  | { readonly document: undefined; readonly name: string; readonly error: "damaged" | "locked" };

// Only generated pages from the motion entries are used here.
export const usePreview = controller(function usePreview(): PreviewController {
  return { document: undefined };
});
