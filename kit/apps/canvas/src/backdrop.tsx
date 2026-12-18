// The image background. There is no image element yet: a composition of gradients and blurred
// shapes stands in for a photograph behind frosted surfaces.
import { memo, type FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface BackdropProps {
  readonly w: number;
  readonly h: number;
}

//
// Style.
//

const Gradient = tiwi.view`
  bg-linear-to-br
  from-amber-200
  via-rose-300
  to-sky-400
`;

const Blob = tiwi.view`
  rounded-full

  ${{
    tone: {
      violet: `
        bg-violet-500
        blur-2xl
        opacity-70
      `,
      emerald: `
        bg-emerald-400
        blur-2xl
        opacity-70
      `,
      yellow: `
        bg-yellow-300
        blur-xl
        opacity-80
      `,
      slate: `
        bg-slate-900
        blur-xl
        opacity-40
      `,
    },
  }}
`;

//
// Component.
//

const BackdropBody: FC<BackdropProps> = props => {
  const { w, h } = props;
  return (
    <Gradient style={{ abs: [0, 0], w, h, clip: true }}>
      <Blob $tone="violet" style={{ abs: [w * 0.08, h * 0.1], w: w * 0.35, h: w * 0.35 }} />
      <Blob $tone="emerald" style={{ abs: [w * 0.55, h * 0.45], w: w * 0.4, h: w * 0.3 }} />
      <Blob $tone="yellow" style={{ abs: [w * 0.35, h * 0.05], w: w * 0.2, h: w * 0.2 }} />
      <Blob $tone="slate" style={{ abs: [w * 0.15, h * 0.6], w: w * 0.25, h: w * 0.12 }} />
    </Gradient>
  );
};

export const Backdrop = memo(BackdropBody) as typeof BackdropBody;
