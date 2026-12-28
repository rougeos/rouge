// What a web view shows over the last picture of a page that stopped, or whose engine does not answer:
// which of the two it is, and the way back. A page without an answer may go on by itself, and then the
// notice goes too.
import type { FC } from "react";
import { Button, Column, Text } from "@rouge-kit/components";
import { Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

export interface WebViewNoticeProps {
  /** Its process is gone. Otherwise it does not answer. */
  readonly isStopped: boolean;
  readonly testID: string | undefined;
  readonly onReload: () => void;
}

//
// Style.
//

const Scrim = tiwi(Column)`
  absolute
  inset-0
  items-center
  justify-center
  gap-3
  p-4
  bg-surface-1/80
`;

//
// Component.
//

export const WebViewNotice: FC<WebViewNoticeProps> = props => {
  const { isStopped, testID, onReload } = props;

  return (
    <Scrim role="status" testID={testID}>
      <Text $size="sm">{isStopped ? <Tr>This page stopped.</Tr> : <Tr>This page is not answering.</Tr>}</Text>
      <Button testID={testID && `${testID}-reload`} onPress={onReload}>
        <Tr>Reload</Tr>
      </Button>
    </Scrim>
  );
};
