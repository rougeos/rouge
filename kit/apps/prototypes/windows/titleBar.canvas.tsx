// Title bar: a dark app under the desktop's own bar (compare), T828. An app that does not draw its
// own header gets the desktop's title bar. That bar is light also when the app is dark, because
// the desktop is not told. The entry shows a dark app as it is today, the same with a dark bar,
// and with a dark bar and the light line inside the edge all round (under the bar two dark apps
// have nothing between them); and a light app, which does not change.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { BarScene } from "./barScene.tsx";

//
// Constants.
//

const SCENES: { id: string; name: Text; isAppDark: boolean; isBarDark: boolean; hasLineAllRound: boolean }[] = [
  { id: "tb-today", name: t`Dark app, today`, isAppDark: true, isBarDark: false, hasLineAllRound: false },
  { id: "tb-dark", name: t`A: dark bar`, isAppDark: true, isBarDark: true, hasLineAllRound: false },
  { id: "tb-line", name: t`B: dark bar, light line all round`, isAppDark: true, isBarDark: true, hasLineAllRound: true },
  { id: "tb-light", name: t`Light app (does not change)`, isAppDark: false, isBarDark: false, hasLineAllRound: false },
];

//
// Style.
//

const Page = tiwi(Column)`
  w-[1144px]
  items-start
  gap-4
`;

const Scenes = tiwi(Row)`
  flex-wrap
  items-start
  gap-6
`;

const Scene = tiwi(Column)`
  items-start
  gap-2
`;

const SceneName = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const TitleBarCompare: FC = () => (
  <Page>
    <Note>
      <Tr>Apps that do not draw their own header get the desktop's title bar. With a dark bar, the window's shadow and edge lines are dark's too. Look at the front window's bar, then at its left side, where it lies over the dark window behind: in A the light line stops under the bar, in B it goes all round.</Tr>
    </Note>
    <Scenes>
      {SCENES.map(({ id, name, isAppDark, isBarDark, hasLineAllRound }) => (
        <Scene key={id}>
          <SceneName>{name}</SceneName>
          <BarScene isAppDark={isAppDark} isBarDark={isBarDark} hasLineAllRound={hasLineAllRound} testID={id} />
        </Scene>
      ))}
    </Scenes>
  </Page>
);

//
// Entries.
//

export const TitleBarEntry = entry("Title bar: a dark app under the desktop's own bar (compare)", () => <TitleBarCompare />, {
  group: "Prototypes/Windows", size: "content", padding: 24,
});
