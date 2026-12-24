// The old emoji size, the new one and the Mac's, side by side in text fields (T131): a dev-only
// trial on its branch, not to land as it is.
import { entry } from "@rouge-kit/canvas";
import { FieldSizes } from "./fieldSizes.tsx";

//
// Entries.
//

export const Fields = entry("Emoji: old, new and the Mac's size, in text fields", () => <FieldSizes />, { group: "Prototypes/Emoji", size: "content" });
