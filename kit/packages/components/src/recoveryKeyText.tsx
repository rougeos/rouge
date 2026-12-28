// A recovery key that the app never has (T1984, docs/proposals/password-field.md, section 4): the
// framework draws it from the handle that `accountsService` gives, in its groups, and nothing selects it.
// A screen reader is told it letter by letter. Leaving the tree wipes it: keep this on the page until the
// person has said that they keep the key. It breaks over
// lines where it has to: it counts as read only once all of it is on screen.
import { useSyncExternalStore, type FC } from "react";
import type { RecoveryKey } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Text } from "./text.tsx";

//
// Props.
//

export interface RecoveryKeyTextProps {
  /** A `RecoveryKeyOffer`'s `recoveryKey`. */
  readonly of: RecoveryKey;
  readonly testID?: string;
}

//
// Style.
//

const Key = tiwi(Text)`
  text-base
  font-mono
  whitespace-normal
`;

//
// Component.
//

export const RecoveryKeyText: FC<RecoveryKeyTextProps> = props => {
  const { of, testID } = props;
  const isForgotten = useSyncExternalStore(of.subscribe, () => of.isForgotten);

  return <Key recoveryKey={isForgotten ? undefined : of} testID={testID} />;
};
