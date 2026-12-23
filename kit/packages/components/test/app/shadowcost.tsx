// T490, a trial: what a frame costs while windows made of the material move, with the shadow on an
// unfilled box around the material (fd-tall, as before) and on the box that has the material (fd-plain, as after).
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

const MATERIAL = { fill: { l: "#ffffffcc", d: "#1e1e1ec2" }, bblur: 30, bsat: 2.4 };
const SIZE = { w: 400, h: 260 };
const N = [0, 1, 2, 3, 4, 5];

interface SideProps { readonly testID: string; readonly isOnCaster: boolean }

const Page = tiwi.view`
  flex
  flex-row
  gap-6
  p-6
  bg-white
  w-full
  h-full
`;

const Scroll = tiwi.scroll`
  w-[540px]
  h-[800px]
  shrink-0
`;

const Ground = tiwi.view`
  flex
  flex-col
  shrink-0
  gap-[70px]
  p-[70px]
  bg-linear-to-br
  from-[#3d9ae0]
  via-[#e05b8a]
  to-[#e0b040]
`;

const Caster = tiwi.view`
  shrink-0
  rounded-window
  corner-continuous
  shadow-window
`;

const Frame = tiwi.view`
  w-full
  h-full
  overflow-hidden
  rounded-window
  corner-continuous
  ring-[0.5px]
  ring-window-rim
`;

const Side: FC<SideProps> = props => {
  const { testID, isOnCaster } = props;
  return (
    <Scroll testID={testID}>
      <Ground>
        {N.map(i => <Caster key={i} style={isOnCaster ? { ...MATERIAL, ...SIZE } : SIZE}><Frame style={isOnCaster ? undefined : MATERIAL} /></Caster>)}
      </Ground>
    </Scroll>
  );
};

render(<Page><Side testID="fd-tall" isOnCaster={false} /><Side testID="fd-plain" isOnCaster /></Page>);
