import { useLayoutEffect, useRef, useState, type FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog, RadioGroup } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { AppEntry, AppQuestion, AppsPlaceController } from "./useAppsPlace.ts";

//
// Props.
//

interface AppDialogProps {
  readonly apps: AppsPlaceController;
  readonly current: AppEntry;
  readonly question: AppQuestion;
  readonly testID: string;
  readonly onShowFolder: (app: AppEntry) => void;
}

//
// Style.
//

const Data = tiwi.text`
  text-sm
  font-semibold
  text-primary-solid
  whitespace-normal
`;

const Note = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const AppDialog: FC<AppDialogProps> = props => {
  const { apps, current, question, testID, onShowFolder } = props;
  const [choice, setChoice] = useState<"keep" | "delete">("keep");
  // A late press after dismissal, or a second press on the same prompt,
  // cannot repeat an action. A different row unmounts this dialog.
  const isOpen = useRef(false);
  useLayoutEffect(() => {
    isOpen.current = true;
    return () => {
      isOpen.current = false;
    };
  }, []);
  const name = current.name;
  if (question === "uninstalled" || question === "startFailed" || question === "noAnswer") {
    return (
      <CommandScope name="app-confirmation" isModal>
        <Dialog
          title={question === "noAnswer" ? t`No Answer` : t`Couldn’t Open`}
          description={question === "uninstalled" ? t`“${name}” is uninstalled. Its data is still kept.`
            : question === "noAnswer" ? t`“${name}” didn’t answer. It may still open.`
            : t`“${name}” couldn’t be started.`}
          testID={`${testID}-problem`}
          onConfirm={apps.cancel}
        />
      </CommandScope>
    );
  }
  if (question === "showData") {
    return (
      <CommandScope name="app-confirmation" isModal>
        <Dialog
          title={current.isInstalled ? t`Show data for “${name}”?` : t`Show saved data for “${name}”?`}
          description={t`These files may contain private information. They’re read-only here. You can copy them to another folder.`}
          confirmLabel={t`Show App Data`}
          testID={`${testID}-confirmation`}
          onCancel={() => {
            isOpen.current = false;
            apps.cancel();
          }}
          onConfirm={() => {
            if (!isOpen.current || current.hasData === false) return;
            isOpen.current = false;
            onShowFolder(current);
            apps.cancel();
          }}
        >
          {current.hasData === undefined ? <Note><Tr>Files can’t tell whether this app has saved data.</Tr></Note> : undefined}
        </Dialog>
      </CommandScope>
    );
  }

  const reinstall = question === "reinstall";
  const reset = current.isSystemApp;
  const saved = !current.isInstalled;
  const canChoose = current.isInstalled && !reset && current.hasData !== false;
  const removeData = saved || (canChoose && choice === "delete");
  const publisher = current.publisher ?? "";
  const title = reinstall ? t`Reinstall App?` : reset ? t`Reset App?` : saved ? t`Delete Saved Data?` : t`Remove App?`;
  const confirm = reinstall ? t`Reinstall` : reset ? t`Reset App` : saved ? t`Delete Data`
    : removeData ? t`Remove App and Data` : canChoose ? t`Remove App Only` : t`Remove App`;

  return (
    <CommandScope name="app-confirmation" isModal>
      <Dialog
        title={title}
        description={reinstall ? t`Reinstall “${name}” from the original publisher, ${publisher}? The app will be able to use its saved data again.`
          : reset ? t`Resetting “${name}” deletes its data, settings and any documents saved in App Home. The app stays installed.`
          : saved ? t`“${name}” is already uninstalled. This deletes its data, settings and any documents saved in App Home.`
          : !canChoose ? t`“${name}” from ${publisher} will be removed from your account along with its permissions. It has no saved data.`
          : t`“${name}” from ${publisher} will be removed from your account along with its permissions.`}
        confirmLabel={confirm}
        loss={reinstall ? undefined : "chosen"}
        testID={`${testID}-confirmation`}
        onCancel={() => {
          isOpen.current = false;
          apps.cancel();
        }}
        onConfirm={() => {
          if (!isOpen.current) {
            return;
          }
          isOpen.current = false;
          apps.act(current, reinstall ? "reinstall" : reset ? "reset" : removeData ? "delete" : "keep");
          apps.cancel();
        }}
      >
        {canChoose && !reinstall ? (
          <>
            <Data>
              {current.size ? t`${current.size} saved on this device` : <Tr>Data size unknown</Tr>}
            </Data>
            <RadioGroup<"keep" | "delete">
              label={t`App data and settings`}
              options={[
                { value: "keep", label: t`Keep data and settings` },
                { value: "delete", label: t`Keep nothing` },
              ]}
              value={choice}
              onChange={setChoice}
              testID={`${testID}-removal`}
            />
            <Note><Tr>“Keep nothing” deletes the app’s data, settings and any documents saved in App Home.</Tr></Note>
          </>
        ) : undefined}
      </Dialog>
    </CommandScope>
  );
};
