// One disk: what it is, what is on it, why it cannot be used, and the button that chooses it.
import type { FC } from "react";
import { Button, Column, Row, Text } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { InstallerDisk } from "@rouge-kit/system/installer";
import { diskHolds, diskName } from "./diskWords.ts";
import { noteWords } from "./noteWords.ts";

//
// Props.
//

interface DiskRowProps {
  readonly disk: InstallerDisk;
  readonly isBusy: boolean;
  readonly onChoose: (disk: number) => void;
}

//
// Style.
//

const Card = tiwi(Row)`
  items-center
  gap-3
  p-3
  rounded-lg
  border-hairline
  border-line-1
`;

const About = tiwi(Column)`
  flex-1
  min-w-0
  gap-1
`;

const Name = tiwi.text`
  whitespace-normal
  font-semibold
  text-primary
`;

const Detail = tiwi.text`
  whitespace-normal
  text-secondary
`;

//
// Component.
//

export const DiskRow: FC<DiskRowProps> = props => {
  const { disk, isBusy, onChoose } = props;
  const { id, verdict, note } = disk;
  const isOffered = verdict === "erase" || verdict === "erase_named" || verdict === "erase_shared";

  // A reader comes to the button alone, so it says which disk it is and all that stands beside it.
  const name = diskName(disk);
  const about = [...diskHolds(disk), ...(note ? [noteWords(note)] : [])].map(String).join(" · ");

  return (
    <Card role="group" testID={`installer-disk-${id}`}>
      <About>
        <Name>{diskName(disk)}</Name>
        {diskHolds(disk).map((words, place) => <Detail key={place}>{words}</Detail>)}
        {note ? <Detail>{noteWords(note)}</Detail> : undefined}
      </About>
      {isOffered ? <Button label={t`Choose ${name}`} description={about} isDisabled={isBusy} testID={`installer-choose-${id}`} onPress={() => onChoose(id)}><Tr>Choose</Tr></Button> : undefined}
    </Card>
  );
};
