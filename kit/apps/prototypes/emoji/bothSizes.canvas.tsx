// The old and the new emoji size side by side in text fields (T131): a dev-only trial on its
// branch, not to land as it is.
import { entry } from "@rouge-kit/canvas";
import { BothSizes } from "./bothSizes.tsx";

//
// Entries.
//

export const Fields = entry("Emoji: old and new size, in text fields", () => <BothSizes />, { group: "Prototypes/Emoji", size: "content" });
