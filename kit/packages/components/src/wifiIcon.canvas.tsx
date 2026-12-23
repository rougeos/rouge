// The Wi-Fi icon (T676): our own drawing, from the menu bar's round with the owner (T430), its
// three weaker levels and its off form (kit/design/icons/solid/wifi.mjs), at 16, 20 and 32 pt, in
// light and dark, on the menu bar's black and on a window's chrome; then in a list, at rest and
// selected in the accent. The owner, 2026-12-23, of the five with the bars that are not lit at 30%:
// "Yes. Good. Ship it."
//
// Nothing here asks for a filled icon: a drawing that is only filled is drawn so by itself, and its
// faint parts with it. test/wifi-icon.mjs reads the tones from this entry's pictures.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { wifi, wifiHigh, wifiLow, wifiOff, wifiZero, type Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { List, type ListItem } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";

//
// Types.
//

type Appearance = "light" | "dark";
type GroundName = "bar" | "window";

interface Level {
  readonly icon: IconData;
  readonly caption: string;
}

//
// Constants.
//

const LEVELS: readonly Level[] = [
  { icon: wifi, caption: "Full" },
  { icon: wifiHigh, caption: "Good" },
  { icon: wifiLow, caption: "Weak" },
  { icon: wifiZero, caption: "None" },
  { icon: wifiOff, caption: "Off" },
];

const SIZES: readonly number[] = [16, 20, 32];

const ROWS: readonly ListItem[] = LEVELS.map(level => ({ id: level.icon.name, title: level.caption, icon: level.icon }));
const ALL: readonly string[] = ROWS.map(row => row.id);

//
// Props.
//

interface OnGroundProps {
  readonly label: string;
  readonly ground: GroundName;
  readonly appearance: Appearance;
}

interface AppearanceColumnProps {
  readonly appearance: Appearance;
}

//
// Style.
//

const Appearances = tiwi(Row)`
  items-start
  gap-4
`;

const Sheet = tiwi(Column)`
  gap-4
  p-4
  rounded-xl
  corner-continuous
  bg-surface-1
`;

// 344 less the ground's padding is 320: each of the five cells starts on a whole point.
const Block = tiwi(Column)`
  gap-1.5
  w-[344px]
`;

const Ground = tiwi(Column)`
  gap-2
  p-3
  rounded-lg
  corner-continuous

  ${{
    ground: {
      bar: `
        bg-black
        text-white/90
      `,
      window: `
        bg-chrome
        text-primary
      `,
    },
  }}
`;

const Strip = tiwi(Row)`
  items-center
  h-10
`;

const Cell = tiwi(Row)`
  items-center
  justify-center
  w-0
  grow
`;

const Captions = tiwi(Row)`
  px-3
`;

const Caption = tiwi.text`
  w-0
  grow
  text-xs
  text-center
  text-secondary
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const ListBox = tiwi(Column)`
  h-[120px]
`;

//
// Component.
//

const OnGround: FC<OnGroundProps> = props => {
  const { label, ground, appearance } = props;

  return (
    <Block>
      <Label>{label}</Label>
      <Ground $ground={ground}>
        {SIZES.map(size => (
          <Strip key={size}>
            {LEVELS.map(level => (
              <Cell key={level.caption}>
                <Icon icon={level.icon} size={size} label={level.caption} testID={`wi-${appearance}-${ground}-${size}-${level.icon.name}`} />
              </Cell>
            ))}
          </Strip>
        ))}
      </Ground>
      <Captions>{LEVELS.map(level => <Caption key={level.caption}>{level.caption}</Caption>)}</Captions>
    </Block>
  );
};

const AppearanceColumn: FC<AppearanceColumnProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <OnGround label="On the menu bar's black: 16, 20 and 32 pt" ground="bar" appearance={appearance} />
      <OnGround label="On a window" ground="window" appearance={appearance} />
      <Block>
        <Label>In a list</Label>
        <ListBox><List label="Signals" items={ROWS} testID={`wi-${appearance}-rest`} /></ListBox>
      </Block>
      <Block>
        <Label>In a list, selected</Label>
        <ListBox>
          <List label="Signals" items={ROWS} selectionMode="multiple" look="accent" forceState={["focus"]} defaultSelected={ALL} testID={`wi-${appearance}-selected`} />
        </ListBox>
      </Block>
    </Sheet>
  );
};

//
// Entries.
//

export const WifiIcon = entry("Wi-Fi icon", () => (
  <Preview>
    <Appearances>
      <AppearanceColumn appearance="light" />
      <AppearanceColumn appearance="dark" />
    </Appearances>
  </Preview>
), { group: "Foundations/Icons", size: "content" });
