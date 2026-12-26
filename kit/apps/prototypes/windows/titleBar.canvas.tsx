// Title bar: a dark app under the desktop's own bar (compare), T828. An app that does not draw its
// own header gets the desktop's title bar. The owner chose a dark bar for a dark app and the light
// line all round the window, both exactly as on our own windows (2026-12-26: "I don't want 2
// different versions"). So the entry shows such an app beside one of ours, each in front once, dark
// and light, and both are the same component.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { BarScene } from "./barScene.tsx";
import { CornerCloseUp } from "./cornerCloseUp.tsx";

//
// Constants.
//

const SCENES: { id: string; name: Text; isDark: boolean; isOursInFront: boolean }[] = [
  { id: "tb-dark-other", name: t`Dark: another maker's app in front of ours`, isDark: true, isOursInFront: false },
  { id: "tb-dark-ours", name: t`Dark: ours in front of it`, isDark: true, isOursInFront: true },
  { id: "tb-light-other", name: t`Light: another maker's app in front of ours`, isDark: false, isOursInFront: false },
  { id: "tb-light-ours", name: t`Light: ours in front of it`, isDark: false, isOursInFront: true },
];

const CORNERS: { id: string; name: Text; isDark: boolean; isOurs: boolean }[] = [
  { id: "tb-corner-dark-other", name: t`Dark: another maker's app, 4×`, isDark: true, isOurs: false },
  { id: "tb-corner-dark-ours", name: t`Dark: ours, 4×`, isDark: true, isOurs: true },
  { id: "tb-corner-light-other", name: t`Light: another maker's app, 4×`, isDark: false, isOurs: false },
  { id: "tb-corner-light-ours", name: t`Light: ours, 4×`, isDark: false, isOurs: true },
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
      <Tr>An app that does not draw its own header gets the desktop's title bar. Here that window and our own are the same component: the same edge, corners, shadow, controls and bar color.</Tr>
    </Note>
    <Scenes>
      {CORNERS.map(({ id, name, isDark, isOurs }) => (
        <Scene key={id}>
          <SceneName>{name}</SceneName>
          <CornerCloseUp isDark={isDark} isOurs={isOurs} testID={id} />
        </Scene>
      ))}
    </Scenes>
    <Scenes>
      {SCENES.map(({ id, name, isDark, isOursInFront }) => (
        <Scene key={id}>
          <SceneName>{name}</SceneName>
          <BarScene isDark={isDark} isOursInFront={isOursInFront} testID={id} />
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
