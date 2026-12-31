// Sound on the canvas (T2222): the bar's item and the column's tile, each with its menu open, in the
// states of design/status-items.md, section 4.2. Both over a fake of their one controller, with
// made-up devices; a snapshot draws each in light and in dark.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { fixtureInputs, fixtureOutput, fixtureOutputs, fixtureSoundRow, soundFixture } from "@rouge-kit/shell-controls/soundFixture";
import { SoundTile } from "@rouge-kit/shell-controls/soundTile";
import { useSound, type SoundController } from "@rouge-kit/shell-controls/useSound";
import { tiwi } from "@rouge-kit/style";
import { SoundStatus } from "./soundStatus.tsx";

//
// Props.
//

interface CaseProps {
  readonly controller: SoundController;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
`;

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

const Column = tiwi.view`
  flex
  flex-col
  items-end
  w-[460px]
  h-[460px]
  p-4
  bg-black
  rounded-xl
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { controller } = props;
  return (
    <Preview>
      <Fakes fakes={[fake(useSound, () => controller)]}>
        <Page role="none">
          <Bar role="none">
            <SoundStatus isMenuInitiallyOpen />
          </Bar>
          <Column appearance="dark">
            <SoundTile toggleRef={() => undefined} isMenuInitiallyOpen testID="sound-tile" />
          </Column>
        </Page>
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Sound", size: [900, 520] as [number, number], padding: 24, background: "sunken" as const };

export const TwoOfEach = entry("Two outputs, two microphones", () => <Case controller={soundFixture()} />, OPTIONS);

const LONG_OUTPUT = "Living Room Television Speakers (HDMI eARC)";

export const LongNames = entry("Long device names", () => <Case controller={soundFixture({
  output: { ...fixtureOutput, name: LONG_OUTPUT },
  outputs: [
    fixtureSoundRow(1, LONG_OUTPUT, true),
    fixtureSoundRow(2, "Professional Studio Reference Monitor Controller, Digital Stereo Output (IEC958)"),
  ],
  inputs: [
    fixtureSoundRow(3, "Kopfhörer mit Mikrofon für die Besprechung im großen Konferenzraum", true),
    fixtureSoundRow(4, "ميكروفون قاعة الاجتماعات الكبيرة في الطابق الثاني من المبنى"),
  ],
})} />, OPTIONS);

export const Muted = entry("Muted", () => <Case controller={soundFixture({ level: 0, output: { ...fixtureOutput, isMuted: true } })} />, OPTIONS);

export const LongName = entry("A long name", () => <Case controller={soundFixture({ outputs: [fixtureSoundRow(1, "Cinema Display with a Very Long Name Speakers Digital Stereo (HDMI)", true), fixtureOutputs[1]] })} />, OPTIONS);

export const Gone = entry("Unplugged while open", () => <Case controller={soundFixture({ outputs: [fixtureOutputs[0], { ...fixtureOutputs[1], isGone: true }] })} />, OPTIONS);

export const Failed = entry("Couldn't switch", () => <Case controller={soundFixture({ failure: fixtureInputs[1] })} />, OPTIONS);

export const NoMicrophone = entry("No microphone, no Settings", () => <Case controller={soundFixture({ inputs: [], hasSettings: false })} />, OPTIONS);

export const NoDevice = entry("No device", () => <Case controller={soundFixture({ output: undefined, level: undefined, outputs: [], inputs: [] })} />, OPTIONS);

export const NoServer = entry("No sound server, nothing", () => <Case controller={soundFixture({ state: "absent" })} />, OPTIONS);
