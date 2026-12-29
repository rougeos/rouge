// Game mode's sign on the canvas (T1961): the bar's item with its menu open, over a fake of its
// controller; a snapshot draws each in light and in dark.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { GameStatus } from "./gameStatus.tsx";
import { useGameMode } from "./useGameMode.ts";

//
// Props.
//

interface CaseProps {
  readonly isOn: boolean;
  readonly isStopped: boolean;
}

//
// Style.
//

// The bar's black, with the item at its end, where the menu has its room below.
const Bar = tiwi.view`
  flex
  flex-row
  justify-end
  w-[360px]
  h-7
  px-4
  bg-black
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { isOn, isStopped } = props;
  return (
    <Preview>
      <Fakes fakes={[fake(useGameMode, () => ({ game: { name: "Chess", icon: undefined, isOn, isStopped }, toggle: () => undefined }))]}>
        <Bar role="none">
          <GameStatus isMenuInitiallyOpen />
        </Bar>
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Game Mode", size: [420, 160] as [number, number], padding: 24, background: "sunken" as const };

export const On = entry("On", () => <Case isOn isStopped={false} />, OPTIONS);

export const NotInFront = entry("The game is not in front", () => <Case isOn={false} isStopped={false} />, OPTIONS);

export const TurnedOff = entry("Turned off for this game", () => <Case isOn={false} isStopped />, OPTIONS);
