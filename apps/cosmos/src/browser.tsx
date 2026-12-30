// The single live Cosmos page (T503). The layout choices remain in the T2058 preview.
import { useState, type FC } from "react";
import { Column, IconButton, JoinedButtons, TextInput, Toolbar, WindowContent, WindowFrame } from "@rouge-kit/components";
import { chevronLeft, chevronRight, globe, rotateCw, x } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView } from "@rouge-kit/web";
import { useBrowser } from "./useBrowser.ts";

//
// Constants.
//

// The app ends with its only window.
const onClose = () => {};

//
// Props.
//

interface BrowserProps {
  readonly defaultAddress: string | undefined;
  readonly testID: string;
}

//
// Style.
//

const Address = tiwi(Column)`
  flex-1
`;

const PageTitle = tiwi.text`
  w-44
  text-xs
  font-semibold
  text-primary
  truncate-fade
  inactive:text-secondary-material
`;

//
// Component.
//

export const Browser: FC<BrowserProps> = props => {
  const { defaultAddress, testID } = props;
  const { page, state, isInitiallyBlank, visit, back, forward, reload, stop } = useBrowser(defaultAddress);
  const { address, pending, title, isLoading, canGoBack, canGoForward } = state;
  const [draft, setDraft] = useState<string>();
  const [isInvalid, setInvalid] = useState(false);
  const currentAddress = address === "about:blank" ? "" : address;
  const idleAddress = pending && (pending.isFromPerson || currentAddress === "") ? pending.address : currentAddress;
  const name = t`Cosmos`;
  const pageTitle = title || name;

  const edit = (value: string | undefined) => {
    setDraft(value);
    setInvalid(false);
  };
  const submit = (value: string) => {
    if (visit(value)) {
      edit(undefined);
    } else {
      setInvalid(true);
    }
  };

  return (
    <Window title={pageTitle} isLoading={isLoading} onClose={onClose}>
      <WindowFrame
        title={pageTitle}
        isAppWindow
        layout="unified"
        testID={testID}
        toolbar={
          <Toolbar label={name}>
            <JoinedButtons label={t`Navigation`}>
              <IconButton label={t`Back`} icon={chevronLeft} isDisabled={!canGoBack} testID={`${testID}-back`} onPress={back} />
              <IconButton label={t`Forward`} icon={chevronRight} isDisabled={!canGoForward} testID={`${testID}-forward`} onPress={forward} />
            </JoinedButtons>
            <IconButton
              label={isLoading ? t`Stop` : t`Reload`}
              icon={isLoading ? x : rotateCw}
              testID={isLoading ? `${testID}-stop` : `${testID}-reload`}
              onPress={isLoading ? stop : reload}
            />
            <Address role="none" onFocusWithin={hasFocus => { if (!hasFocus) { edit(undefined); } }}>
              <TextInput
                label={t`Address`}
                value={draft ?? idleAddress}
                placeholder={t`Enter a web address`}
                variant="light"
                error={isInvalid ? t`Enter an HTTP or HTTPS address without a username or password.` : undefined}
                spelling="off"
                shouldAutoFocus={isInitiallyBlank}
                leading={globe}
                testID={`${testID}-address`}
                onChange={edit}
                onSubmit={submit}
                onCancel={() => edit(undefined)}
              />
            </Address>
            <PageTitle role="heading" testID={`${testID}-title`}>{pageTitle}</PageTitle>
          </Toolbar>
        }
      >
        <WindowContent isAlone>
          <WebView page={page} testID={`${testID}-page`} />
        </WindowContent>
      </WindowFrame>
    </Window>
  );
};
