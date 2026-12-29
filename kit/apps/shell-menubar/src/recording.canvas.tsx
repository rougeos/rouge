// The menu of the sign that the microphone is in use (D87), open. The sign in the whole bar is
// topBar.canvas.tsx's.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { RecordingStatus } from "./recordingStatus.tsx";
import { useRecording, type RecordingController } from "./useRecording.ts";

//
// Constants.
//

const TWO: RecordingController = {
  state: "recording",
  recorders: [
    { key: "com.rougeos.Notes", label: "Notes", app: { file: undefined }, open: () => undefined },
    { key: "/ffmpeg", label: "A program that calls itself ffmpeg", app: undefined, open: undefined },
  ],
  spoken: undefined,
};

const NOT_KNOWN: RecordingController = { state: "notKnown", recorders: [], spoken: undefined };

//
// Props.
//

interface CaseProps {
  readonly recording: RecordingController;
}

//
// Style.
//

const Screen = tiwi.view`
  flex
  flex-row
  justify-end
  items-start
  w-[520px]
  h-[180px]
  px-4
  bg-black
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { recording } = props;
  return (
    <Preview>
      <Fakes fakes={[fake(useRecording, () => recording)]}>
        <Screen role="none">
          <RecordingStatus isMenuInitiallyOpen />
        </Screen>
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Microphone menu", size: [568, 228] as [number, number], padding: 24, background: "sunken" as const };

export const Recording = entry("In use", () => <Case recording={TWO} />, OPTIONS);

export const NotKnown = entry("Not known", () => <Case recording={NOT_KNOWN} />, OPTIONS);
