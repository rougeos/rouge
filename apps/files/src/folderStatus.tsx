import type { FC } from "react";
import { Button, EmptyState } from "@rouge-kit/components";
import { folderLock, folderOpen, folderX, searchX } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";

//
// Props.
//

export interface FolderStatusProps {
  readonly isLoading: boolean;
  readonly error: string | undefined;
  readonly isDisabled: boolean;
  readonly testID: string;
  readonly onClearSearch: (() => void) | undefined;
  readonly onParent: (() => void) | undefined;
  readonly onRetry: () => void;
}

//
// Component.
//

export const FolderStatus: FC<FolderStatusProps> = props => {
  const { isLoading, error, isDisabled, testID, onClearSearch, onParent, onRetry } = props;
  const isDenied = error === "EACCES" || error === "EPERM";
  const reason = isDenied ? t`You don’t have permission to open this folder.`
    : error === "ENOENT" ? t`The folder couldn’t be found at this location.` : undefined;
  const up = onParent && (
    <Button isDisabled={isDisabled} testID={`${testID}-parent`} onPress={onParent}><Tr>Go Up</Tr></Button>
  );

  return (
    <EmptyState
      title={error ? t`Can’t Open This Folder` : onClearSearch ? t`No Matching Items` : t`This Folder Is Empty`}
      description={reason}
      icon={isDenied ? folderLock : error ? folderX : onClearSearch ? searchX : folderOpen}
      isLoading={isLoading}
      testID={testID}
    >
      {error ? (
        <>
          {up}
          <Button variant="primary" isDisabled={isDisabled} testID={`${testID}-retry`} onPress={onRetry}><Tr>Retry</Tr></Button>
        </>
      ) : onClearSearch ? (
        <Button isDisabled={isDisabled} testID={`${testID}-clear`} onPress={onClearSearch}><Tr>Clear Search</Tr></Button>
      ) : up}
    </EmptyState>
  );
};
