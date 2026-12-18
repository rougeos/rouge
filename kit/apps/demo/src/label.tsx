// Text in the screens' two inks and sizes.
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

export const Label = tiwi.text`
  text-sm
  text-ink

  ${{
    tone: {
      muted: "text-muted",
      ink: "text-ink",
    },
    size: {
      xs: "text-xs",
      sm: "text-sm",
      base: "text-base",
    },
  }}
`;
