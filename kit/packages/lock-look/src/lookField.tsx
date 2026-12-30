// The password's field in a look that is tried out (T2742; fieldLook.ts): a pane or a line of its own
// in the place of the library's field, with the same metrics. A trial for the canvas: it has no
// input's role, which the chosen look gets when it is built.
import { useContext, type FC, type ReactNode } from "react";
import { useMetrics, type ControlSize } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { FieldLookValue } from "./fieldLook.ts";
import { Frost } from "./frost.ts";

//
// Props.
//

interface LookFieldProps {
  readonly look: FieldLookValue;
  readonly placeholder: Text | undefined;
  readonly size: ControlSize;
  readonly typed: number;
  readonly isInvalid: boolean;
  readonly isClosed: boolean;
  readonly trailing?: ReactNode;
}

//
// Style.
//

const Pane = tiwi.view`
  relative
  w-full
  corner-continuous

  ${{
    kind: {
      today: "",
      glass: `
        rounded-[10px]
        bg-black/45
      `,
      tint: `
        rounded-full
        bg-black/55
      `,
      material: `
        rounded-full
        bg-material
      `,
      line: "",
    },
    // One value for the whole border, as the style compiler wants: what is said (refused, more contrast)
    // goes before the look's own.
    edge: {
      none: "",
      glass: `
        border
        border-white/50
      `,
      material: `
        border-hairline
        border-line-1
      `,
      line: `
        border-b
        border-white/70
      `,
      strong: `
        border-2
        border-white
      `,
      strongLine: `
        border-b-2
        border-white
      `,
      refused: `
        border-2
        border-[#ff6961]
      `,
      refusedLine: `
        border-b-2
        border-[#ff6961]
      `,
    },
    blurred: "backdrop-blur-xl",
    bar: "backdrop-material",
    opaque: `bg-[#2b2b30]`,
    strongFill: `bg-black/75`,
    solid: `bg-surface-2`,
    closed: `opacity-60`,
  }}
`;

const Placeholder = tiwi.text`
  absolute

  ${{
    ink: {
      white: `text-white/80`,
      strong: `text-white`,
      material: `text-secondary-material`,
      materialStrong: `text-primary`,
    },
  }}
`;

const End = tiwi.view`
  absolute
  top-0
  bottom-0
  inset-e-1
  flex
  flex-row
  items-center
`;

//
// Component.
//

export const LookField: FC<LookFieldProps> = props => {
  const { look, placeholder, size, typed, isInvalid, isClosed, trailing } = props;
  const { kind, isOpaque, isStrong, isBlank } = look;
  const { height, line, lower, pad, text } = useMetrics(size);
  const isFrosted = useContext(Frost);
  const isMaterial = kind === "material";
  const isLine = kind === "line";

  // `abs`: start, top, end, bottom.
  return (
    <>
      <Pane
        role="none"
        style={{ h: height }}
        $kind={kind}
        $blurred={isFrosted && !isOpaque && (kind === "glass" || kind === "tint")}
        $bar={isFrosted && !isOpaque && !isStrong && isMaterial}
        $opaque={isOpaque && !isMaterial}
        $solid={(isOpaque || isStrong) && isMaterial}
        $edge={isInvalid ? (isLine ? "refusedLine" : "refused") : isStrong ? (isLine ? "strongLine" : "strong") : kind === "glass" || kind === "material" || kind === "line" ? kind : "none"}
        $strongFill={isStrong && !isOpaque && !isMaterial}
        $closed={isClosed}
      >
        <End role="none">{trailing}</End>
      </Pane>
      {typed === 0 && !isBlank && placeholder !== undefined ? (
        <Placeholder role="none" $ink={isMaterial ? (isStrong ? "materialStrong" : "material") : isStrong ? "strong" : "white"} style={{ size: text, lh: line, abs: [pad, (height - line) / 2 + lower, pad, null] }}>{placeholder}</Placeholder>
      ) : undefined}
    </>
  );
};
