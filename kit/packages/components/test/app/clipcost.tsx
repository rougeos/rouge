// T1047, a trial: what a frame costs while boxes that clip their content and cast a shadow scroll:
// as one box, which our painting draws as two (fd-tall), and as two boxes written by hand (fd-plain).
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Text } from "@rouge-kit/components";

const N = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

interface SideProps { readonly testID: string; readonly isOneBox: boolean }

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
  gap-[40px]
  p-[70px]
`;

const One = tiwi.view`
  flex
  flex-col
  shrink-0
  w-[400px]
  h-[140px]
  p-3
  overflow-hidden
  rounded-window
  corner-continuous
  bg-surface-1
  shadow-dialog
`;

const Caster = tiwi.view`
  shrink-0
  w-[400px]
  h-[140px]
  rounded-window
  corner-continuous
  bg-surface-1
  shadow-dialog
`;

const Frame = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  p-3
  overflow-hidden
  rounded-window
  corner-continuous
`;

const Side: FC<SideProps> = props => {
  const { testID, isOneBox } = props;
  const lines = [1, 2, 3, 4].map(i => <Text key={i}>A line of text in a box that clips</Text>);
  return (
    <Scroll testID={testID}>
      <Ground>
        {N.map(i => isOneBox ? <One key={i}>{lines}</One> : <Caster key={i}><Frame>{lines}</Frame></Caster>)}
      </Ground>
    </Scroll>
  );
};

render(<Page><Side testID="fd-tall" isOneBox /><Side testID="fd-plain" isOneBox={false} /></Page>);
