// The look Files gives a folder with nothing to list, as its own round draws it (T866), here only to
// stand beside the empty state (T951). It goes when the round is settled.
import type { FC, ReactNode } from "react";
import { Column, Icon } from "@rouge-kit/components";
import type { Icon as IconData } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface FolderStatusProps {
  readonly title: Text;
  readonly reason: Text | undefined;
  readonly icon: IconData;
  readonly testID: string;
  /** The buttons. */
  readonly children: ReactNode;
}

//
// Style.
//

const Status = tiwi(Column)`
  grow
  items-center
  justify-center
  gap-3
  p-6
`;

const Symbol = tiwi(Icon)`
  text-secondary
`;

const Message = tiwi(Column)`
  items-center
  gap-1
`;

const Title = tiwi.text`
  text-base
  font-semibold
  text-primary
  text-center
  whitespace-normal
`;

const Reason = tiwi.text`
  text-sm
  text-secondary
  text-center
  whitespace-normal
`;

//
// Component.
//

export const FolderStatus: FC<FolderStatusProps> = props => {
  const { title, reason, icon, testID, children } = props;
  return (
    <Status role="none" testID={testID}>
      <Symbol icon={icon} size={40} stroke={1.5} />
      <Message role="none">
        <Title>{title}</Title>
        {reason !== undefined && <Reason>{reason}</Reason>}
      </Message>
      {children}
    </Status>
  );
};
