// Compare what an installed app asks for with what it can use now (T2891).
import type { FC } from "react";
import { Column, Row, SectionPart, Select } from "@rouge-kit/components";
import { t, Tr, useLocale } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { folderAccessWords, isEveryFolder } from "@rouge-kit/system";
import { isAllToChange, type FilePermission, type FolderChoice } from "./useAppPermissions.ts";

//
// Props.
//

interface FilePermissionRowProps {
  readonly app: FilePermission;
  readonly isDisabled: boolean;
  readonly isSaving: boolean;
  readonly onChange: (choice: FolderChoice) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-fields
`;

const Header = tiwi(Row)`
  items-center
  gap-controls
`;

const Comparison = tiwi(Row)`
  gap-fields
`;

const Detail = tiwi(Column)`
  flex-1
  gap-0.5
`;

const Name = tiwi.text`
  text-xs
  font-semibold
  text-primary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Access = tiwi.text`
  text-xs
  text-primary
  whitespace-normal
`;

//
// Component.
//

export const FilePermissionRow: FC<FilePermissionRowProps> = props => {
  const { app, isDisabled, isSaving, onChange } = props;
  useLocale();
  const { id, name, requested, isScopeKnown, missing, allowed, state } = app;
  const testID = `settings-files-${id}`;
  const { sentence, names } = folderAccessWords(requested);
  const requestedLabel = isAllToChange(requested) ? t`All Folders`
    : isEveryFolder(requested) ? t`As Requested` : t`Requested Folders Only`;
  const options = [
    ...(state === "previous" ? [{ value: "previous", label: t`All Folders` }] : []),
    ...(state === "partial" ? [{ value: "partial", label: t`Partially Allowed`, isDisabled: true }] : []),
    ...(isScopeKnown ? [{ value: "requested", label: requestedLabel }] : []),
    { value: "none", label: t`No Access` },
  ];
  const canChoose = state !== "pending" && state !== "unavailable";
  // `previous` is all folders, for which `allowed` is left out.
  const given = folderAccessWords(allowed);
  const missingWords = missing.length > 0 ? folderAccessWords(missing) : undefined;

  return (
    <SectionPart testID={testID}>
      <Layout role="group" aria-label={name}>
        <Header role="none">
          <Detail role="none">
            <Name>{name}</Name>
            {name !== id && <Caption>{id}</Caption>}
          </Detail>
          {isSaving && <Caption role="status"><Tr>Saving…</Tr></Caption>}
          {!canChoose && <Caption>{state === "pending" ? <Tr>Ask on Next Open</Tr> : <Tr>Unavailable</Tr>}</Caption>}
          {canChoose && (
            <Select label={t`File access for ${name}`} options={options} value={state} isDisabled={isDisabled}
              testID={`${testID}-choice`} onChange={next => {
                if (next !== state && (next === "requested" || next === "none")) {
                  onChange(next);
                }
              }} />
          )}
        </Header>
        <Comparison role="none">
          <Detail role="none">
            <Caption>{state === "requested" ? <Tr>Requested and Allowed</Tr> : <Tr>Requested</Tr>}</Caption>
            <Access>{sentence}</Access>
            {names !== undefined && <Caption>{names}</Caption>}
            {missingWords && (
              <>
                <Caption><Tr>Not found on this computer</Tr></Caption>
                <Access>{missingWords.sentence}</Access>
                {missingWords.names !== undefined && <Caption>{missingWords.names}</Caption>}
              </>
            )}
          </Detail>
          {canChoose && state !== "requested" && (
            <Detail role="none">
              <Caption><Tr>Allowed</Tr></Caption>
              <Access>{state === "none" ? <Tr>No Access</Tr> : given.sentence}</Access>
              {state !== "none" && given.names !== undefined && <Caption>{given.names}</Caption>}
            </Detail>
          )}
        </Comparison>
      </Layout>
    </SectionPart>
  );
};
