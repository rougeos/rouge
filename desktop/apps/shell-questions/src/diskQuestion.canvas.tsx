// The dialog of a disk that cannot be ejected yet (T111), in each case, over a plain desktop. The dialogs
// are the ones that ship; the disk, the apps and the people are made up.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { DiskGivenDialog } from "./diskGivenDialog.tsx";
import type { DiskApp, DiskUsers } from "./diskHolders.ts";
import { DiskQuestionDialog } from "./diskQuestionDialog.tsx";
import { DiskWaitingNotice } from "./diskWaitingNotice.tsx";

//
// Types.
//

type Case =
  | "oneApp" | "severalApps" | "appAndProgram" | "environment" | "person" | "personAndApp" | "program" | "unknown"
  | "notWhole" | "stillOpen" | "letGo" | "waiting" | "given";

//
// Constants.
//

const CASES: Readonly<Record<Case, string>> = {
  oneApp: "One app",
  severalApps: "Several",
  appAndProgram: "App and program",
  environment: "Environment",
  person: "Another person",
  personAndApp: "Person and app",
  program: "A program",
  unknown: "Not known",
  notWhole: "Not all seen",
  stillOpen: "Still open",
  letGo: "Nothing uses it",
  waiting: "Waiting",
  given: "Given a file",
};
const CASE_ORDER = Object.keys(CASES) as Case[];

const ours = (name: ApprovedApp): DiskApp => ({ id: name, name, icon: approvedIconFile(name) });
const users = (some: Partial<DiskUsers>): DiskUsers => ({ apps: [], programs: [], hasEnvironment: false, hasMore: false, people: [], ...some });

const USERS: Readonly<Record<Exclude<Case, "waiting" | "given">, DiskUsers>> = {
  oneApp: users({ apps: [ours("Photos")] }),
  severalApps: users({ apps: [ours("Photos"), ours("Music"), ours("Files")] }),
  appAndProgram: users({ apps: [ours("Photos")], programs: ["rsync"] }),
  environment: users({ hasEnvironment: true }),
  person: users({ people: ["Ann"] }),
  personAndApp: users({ apps: [ours("Photos")], people: ["Ann"] }),
  program: users({ programs: ["ffmpeg"] }),
  unknown: users({}),
  notWhole: users({ apps: [ours("Files")], hasMore: true }),
  stillOpen: users({ apps: [ours("Photos")] }),
  letGo: users({}),
};

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Screen = tiwi(Column)`
  relative
  w-[800px]
  h-[560px]
  items-center
  justify-center
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Corner = tiwi.view`
  absolute
  top-3
  right-3
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

//
// Component.
//

const Desk: FC<{ readonly kind: Case }> = props => {
  const { kind } = props;
  const [isAsking, setIsAsking] = useState(true);
  const close = () => setIsAsking(false);
  let question;
  if (kind === "waiting") {
    question = (
      <Corner role="none">
        <DiskWaitingNotice disk="Atlas" apps={["Photos"]} onCancel={close} />
      </Corner>
    );
  } else if (kind === "given") {
    question = <DiskGivenDialog disk="Atlas" apps={["Editor"]} onEject={close} onCancel={close} />;
  } else {
    question = <DiskQuestionDialog disk="Atlas" users={USERS[kind]} openCount={USERS[kind].apps.length} isStillOpen={kind === "stillOpen"} hasLetGo={kind === "letGo"} onShow={close} onQuitAndEject={close} onTryAgain={close} onCancel={close} />;
  }

  return (
    <Screen role="none">
      <Fakes fakes={approvedIconFakes()}>
        {isAsking ? question : <Button onPress={() => setIsAsking(true)}>Ask Again</Button>}
      </Fakes>
    </Screen>
  );
};

//
// Entries.
//

export const DiskInUse = entry("Disk in use", () => {
  const k = useKnobs({ case: knob<Case>("oneApp", CASE_ORDER) });
  return (
    <Preview>
      <Page>
        <Desk key={k.case} kind={k.case} />
        <Controls role="none">
          <SegmentedControl label="Case" size="small" options={CASE_ORDER.map(c => ({ value: c, label: CASES[c] }))} value={k.case} onChange={v => setKnobs({ case: v })} />
        </Controls>
      </Page>
    </Preview>
  );
}, { group: "Desktop/Questions", size: "content" });
