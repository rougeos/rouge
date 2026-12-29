import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Text } from "../../src/index.ts";

const Page = tiwi.view`flex flex-col items-start gap-4 p-4`;
const Outer = tiwi.view`flex flex-row flex-wrap gap-2 w-[350px]`;
const Pair = tiwi.view`flex flex-row flex-wrap justify-end grow gap-2`;
const First = tiwi.view`flex flex-row w-[208px] h-6`;
const Second = tiwi.view`flex flex-row w-[93px] h-6`;
const Third = tiwi.view`flex flex-row w-[110px] h-6`;

const App: FC = () => (
  <Page>
    <Outer testID="a">
      <First testID="a1" />
      <Pair testID="ag"><Second testID="a2" /><Third testID="a3" /></Pair>
    </Outer>
    <Outer testID="b">
      <First testID="b1" />
      <Pair testID="bg"><Text testID="b2">Cancel button</Text><Text testID="b3">Open just this once</Text></Pair>
    </Outer>
    <Outer testID="c">
      <First testID="c1" />
      <Pair testID="cg"><Button testID="c2">Cancel</Button><Button testID="c3">Open Once</Button></Pair>
    </Outer>
    <Outer testID="d">
      <Button testID="d1">Immer mit dieser App öffnen</Button>
      <Pair testID="dg"><Button testID="d2">Abbrechen</Button><Button testID="d3">Einmal öffnen</Button></Pair>
    </Outer>
  </Page>
);

render(<App />, { title: "wrap", width: 680, height: 480 });
