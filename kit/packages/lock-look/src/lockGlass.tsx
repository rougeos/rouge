// The pane itself (glassLook.ts), behind whatever stands on it. It fills the element it is in: a pill, or
// with the corner of a field. The dense tints are from measured contrast: white signs hold 4.5 to 1 over a white picture.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Frost } from "./frost.ts";
import { GlassLook } from "./glassLook.ts";

//
// Props.
//

interface LockGlassProps {
  /** A field's corner; else a pill. */
  readonly isField: boolean;
  /** The field in it has the focus: denser, its line solid. */
  readonly isFocused?: boolean;
}

//
// Style.
//

const Pane = tiwi.view`
  absolute
  inset-0
  corner-continuous

  ${{
    shape: {
      pill: "rounded-full",
      field: "rounded-[10px]",
    },
    paint: {
      dense: `
        bg-black/58
        border
        border-white/35
      `,
      denseFocused: `
        bg-black/70
        border
        border-white
      `,
      clear: `
        bg-black/35
        border
        border-white/35
      `,
      clearFocused: `
        bg-black/55
        border
        border-white
      `,
      opaque: `
        bg-[#303033]
        border
        border-white/35
      `,
      opaqueFocused: `
        bg-[#1c1c1e]
        border
        border-white
      `,
      strong: `
        bg-black/90
        border
        border-white/80
      `,
      strongFocused: `
        bg-black
        border-2
        border-white
      `,
    },
    blurred: "backdrop-blur-xl",
  }}
`;

//
// Component.
//

export const LockGlass: FC<LockGlassProps> = props => {
  const { isField, isFocused } = props;
  const look = useContext(GlassLook);
  const isFrosted = useContext(Frost);

  if (!look) {
    return null;
  }
  const kind = look.isStrong ? "strong" : look.isOpaque ? "opaque" : look.version;
  const paint = isFocused ? `${kind}Focused` as const : kind;

  return <Pane role="none" $shape={isField ? "field" : "pill"} $paint={paint} $blurred={isFrosted && !look.isOpaque && !look.isStrong} />;
};
