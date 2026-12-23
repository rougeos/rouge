// The launcher over a white window, for the faint text comparison (T862): the case that the second
// gray does not hold on the see-through material in dark. A copy of the launcher's panel (T972,
// T1068) with a text typed, cut short under its rows; the magnifier and the title of the results
// take the second gray as it is, or the stronger one proposed for the material.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Icon, Row, WindowContent, WindowFrame } from "@rouge-kit/components";
import { camera, search, settings, shoppingBag } from "@rouge-kit/icons";
import type { FaintLook } from "./faint-look.ts";

//
// Constants.
//

const APPS = [
  { key: "settings", icon: settings, name: t`Settings`, hue: "gray", isSelected: true },
  { key: "store", icon: shoppingBag, name: t`Store`, hue: "blue", isSelected: false },
  { key: "screenshot", icon: camera, name: t`Screenshot`, hue: "violet", isSelected: false },
] as const;

//
// Props.
//

interface FaintLauncherProps {
  readonly look: FaintLook;
}

//
// Style.
//

const Stage = tiwi.view`
  relative
  w-[620px]
  h-[270px]
`;

// A white page fills the window, in both appearances.
const Paper = tiwi(Column)`
  grow
  bg-white
`;

const Plate = tiwi(Column)`
  absolute
  top-[52px]
  left-[30px]
  w-[560px]
  overflow-hidden
  rounded-[18px]
  corner-continuous
  bg-material
  backdrop-material
  border-hairline
  border-line-1
  shadow-floating
`;

const Field = tiwi(Row)`
  items-center
  h-14
  gap-3
  px-4

  ${{
    look: {
      today: "text-secondary",
      proposed: `
        text-secondary
        dark:text-white/68
      `,
    },
  }}
`;

const Typed = tiwi.text`
  text-[22px]
  leading-[26px]
  text-primary
`;

const Divider = tiwi.view`
  w-full
  h-[0.5px]
  shrink-0
  bg-line-1
`;

const Results = tiwi(Column)`
  px-1.5
  py-1.5
`;

const Title = tiwi.text`
  h-7
  px-2.5
  pt-1.5
  text-xs
  font-semibold

  ${{
    look: {
      today: "text-secondary",
      proposed: `
        text-secondary
        dark:text-white/68
      `,
    },
  }}
`;

const Item = tiwi(Row)`
  items-center
  h-8
  gap-2.5
  px-2.5
  rounded-md
  corner-continuous
  text-primary

  ${{
    selected: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

const Tile = tiwi(Row)`
  items-center
  justify-center
  shrink-0
  size-[22px]
  rounded-md
  corner-continuous
  text-white

  ${{
    hue: {
      blue: "bg-[#3b82c4]",
      gray: "bg-[#6b7280]",
      violet: "bg-[#7c5cc4]",
    },
  }}
`;

const Name = tiwi.text`
  text-sm
`;

//
// Component.
//

export const FaintLauncher: FC<FaintLauncherProps> = props => {
  const { look } = props;
  return (
    <Stage>
      <WindowFrame title={t`Garden plan.pdf`} width={620} height={270}>
        <WindowContent isAlone><Paper /></WindowContent>
      </WindowFrame>
      <Plate role="dialog" aria-label={t`Launcher`}>
        <Field $look={look}>
          <Icon icon={search} size={22} stroke={1.75} />
          <Typed>s</Typed>
        </Field>
        <Divider role="none" />
        <Results role="listbox" aria-label={t`Results`}>
          <Title $look={look}><Tr>Apps</Tr></Title>
          {APPS.map(app => (
            <Item key={app.key} role="option" aria-label={app.name} aria-selected={app.isSelected} $selected={app.isSelected}>
              <Tile $hue={app.hue}><Icon icon={app.icon} size={14} /></Tile>
              <Name role="none">{app.name}</Name>
            </Item>
          ))}
        </Results>
      </Plate>
    </Stage>
  );
};
