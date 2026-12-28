// A recovery key as Settings shows it once: in its groups, on a dialog's width and on a narrow one. The
// key is made up.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { fakeRecoveryKey } from "@rouge-kit/system/testing";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { RecoveryKeyText } from "./recoveryKeyText.tsx";

//
// Constants.
//

const KEY = "cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv";

//
// Style.
//

const Stage = tiwi(Column)`
  gap-6
  p-6
`;

const Wide = tiwi(Column)`
  w-[420px]
`;

const Narrow = tiwi(Column)`
  w-[200px]
`;

//
// Entries.
//

export const RecoveryKey = entry("Recovery key", () => (
  <Preview>
    <Stage>
      <Wide>
        <RecoveryKeyText of={fakeRecoveryKey(KEY)} testID="recoveryKey" />
      </Wide>
      <Narrow>
        <RecoveryKeyText of={fakeRecoveryKey(KEY)} testID="recoveryKeyNarrow" />
      </Narrow>
    </Stage>
  </Preview>
));
