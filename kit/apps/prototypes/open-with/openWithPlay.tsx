// The chooser over a Files window, to try (T625): a situation to start from, and what becomes of the two
// requests. A default that is set stays set until another situation is chosen, as in T644's examples.
import { useState, type FC } from "react";
import { Button, Column, Preview, Row, SegmentedControl, Select } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../files/files.tsx";
import { DEFAULT_GONE, LEASE_ROW, NO_APP, NO_DEFAULT, NO_OTHER_APP, ONLY_ONE, OTHER, UNREADABLE, type Asked } from "./fixture.ts";
import { OpenWithAnswers } from "./openWithAnswers.tsx";
import { OpenWithChooser } from "./openWithChooser.tsx";

//
// Types.
//

type Situation = "noDefault" | "other" | "defaultGone" | "noOther" | "onlyOne" | "unreadable" | "noApp";
type Size = "usual" | "smallest";
type Outcome = "both" | "notSaved" | "notKnown" | "notOpened";

interface Sent {
  readonly appName: string;
  readonly isOnce: boolean;
}

//
// Constants.
//

const ASKED: Record<Situation, Asked> = {
  noDefault: NO_DEFAULT, other: OTHER, defaultGone: DEFAULT_GONE, noOther: NO_OTHER_APP, onlyOne: ONLY_ONE, unreadable: UNREADABLE, noApp: NO_APP,
};

const SITUATIONS: { value: Situation; label: string }[] = [
  { value: "noDefault", label: "No App Is Set" },
  { value: "other", label: "Open With" },
  { value: "defaultGone", label: "Default App Unavailable" },
  { value: "noOther", label: "No Other App" },
  { value: "onlyOne", label: "Only One Viewer" },
  { value: "unreadable", label: "Can’t Read Preferences" },
  { value: "noApp", label: "No App at All" },
];

const SIZES: { value: Size; label: string }[] = [
  { value: "usual", label: "Usual Window" },
  { value: "smallest", label: "Smallest Window" },
];

/** Files' own: as it opens, and the least it can be made. */
const WINDOWS: Record<Size, { readonly width: number; readonly height: number }> = {
  usual: { width: 980, height: 600 },
  smallest: { width: 680, height: 360 },
};

const OUTCOMES: { value: Outcome; label: string }[] = [
  { value: "both", label: "Goes Well" },
  { value: "notOpened", label: "App Failed to Start" },
  { value: "notSaved", label: "Not Saved" },
  { value: "notKnown", label: "Not Known" },
];

//
// Style.
//

const Page = tiwi(Column)`
  items-start
  gap-4
`;

const Knobs = tiwi(Row)`
  items-center
  gap-3
`;

const Said = tiwi.text`
  text-xs
  text-secondary
`;

const Behind = tiwi.view`
  relative
`;

// A window clips what it draws over itself to its own corners.
const Over = tiwi.view`
  absolute
  inset-0
  overflow-hidden
  rounded-[18px]
  corner-continuous
`;

//
// Component.
//

export const OpenWithPlay: FC = () => {
  const [situation, setSituation] = useState<Situation>("noDefault");
  const [size, setSize] = useState<Size>("usual");
  const [outcome, setOutcome] = useState<Outcome>("both");
  const [savedId, setSavedId] = useState<string | undefined>(undefined);
  const [sent, setSent] = useState<Sent | undefined>(undefined);
  const [shown, setShown] = useState<"chooser" | "answers" | "nothing">("chooser");
  const [said, setSaid] = useState("");
  const start = ASKED[situation];
  const asked: Asked = savedId ? { ...start, defaultId: savedId, defaultFrom: "person", isDefaultGone: false } : start;

  const close = (what: string) => {
    setSaid(what);
    setShown("nothing");
  };

  const open = (id: string, isAlways: boolean) => {
    const appName = [...asked.suggested, ...asked.others].find(a => a.id === id)?.name ?? "";
    setSent({ appName, isOnce: !isAlways });
    if (isAlways && outcome !== "notSaved" && outcome !== "notKnown") {
      setSavedId(id);
    }
    if (outcome === "notOpened" || (isAlways && outcome !== "both")) {
      setShown("answers");
    } else {
      close(isAlways ? `Sent to ${appName}, now the default` : `Sent to ${appName}, this once`);
    }
  };

  return (
    <Page>
      <Knobs>
        <Select
          label="Situation"
          options={SITUATIONS}
          value={situation}
          testID="play-situation"
          onChange={next => {
            setSituation(next as Situation);
            setSavedId(undefined);
            setShown("chooser");
          }}
        />
        <SegmentedControl label="What happens on Open" options={OUTCOMES} value={outcome} testID="play-outcome" onChange={setOutcome} />
      </Knobs>
      <Knobs>
        <SegmentedControl label="Files window" options={SIZES} value={size} testID="play-size" onChange={setSize} />
        <Button testID="play-again" onPress={() => setShown("chooser")}>Ask Again</Button>
        {shown === "nothing" ? <Said>{said}</Said> : undefined}
      </Knobs>
      <Behind style={{ w: WINDOWS[size].width, h: WINDOWS[size].height }}>
        <Files width={WINDOWS[size].width} height={WINDOWS[size].height} initialSelection={[LEASE_ROW]} testID="play-files" />
        {shown === "nothing" ? undefined : (
          <Preview><Over>
            {shown === "answers" && sent && outcome !== "both" ? (
              <OpenWithAnswers
                answers={outcome}
                fileName={asked.fileName}
                fileType={asked.fileType}
                appName={sent.appName}
                isOnce={sent.isOnce}
                testID="play-answers"
                onRepair={() => (outcome === "notOpened" ? setShown("chooser") : close("Settings would open"))}
                onClose={() => close("Closed")}
              />
            ) : (
              <OpenWithChooser
                key={situation}
                asked={asked}
                windowHeight={WINDOWS[size].height}
                testID="play"
                onOpen={open}
                onFindInStore={() => close("The Store would open, given the file type only")}
                onCancel={() => close("Canceled: nothing was opened")}
              />
            )}
          </Over></Preview>
        )}
      </Behind>
    </Page>
  );
};
