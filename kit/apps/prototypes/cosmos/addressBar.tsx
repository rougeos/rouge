// With the tabs across the top: Back, Forward and Reload, an address that stays, and the bookmarks.
// A toolbar like the one above it, so that its controls are as large. A draft belongs
// to this profile's tab (T2240): the owner keys the bar by both.
import { useState, type FC, type ReactNode, type Ref } from "react";
import { Column, CommandIconButton, NavigationButtons, TextInput, Toolbar } from "@rouge-kit/components";
import { bookmarkCheck, bookmarkPlus, globe, house, rotateCw, x } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Reload, SavedPageAgain, StopLoading, ToggleBookmark } from "./commands.ts";
import { LoadingLight } from "./loadingLight.tsx";

//
// Props.
//

interface AddressBarProps {
  readonly address: string;
  /** The pinned tab has gone on from its saved page. */
  readonly isAway: boolean;
  readonly isBookmarked: boolean;
  /** How far the page is, while it loads. */
  readonly load: number | undefined;
  readonly fieldRef: Ref<HostNode>;
  /** At the end: the bookmarks. */
  readonly children: ReactNode;
  /** Opens what was typed, or searches for it. */
  readonly onGo: (value: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  shrink-0
  px-2
  pb-2
`;

const Field = tiwi(Column)`
  relative
  flex-1
`;

//
// Component.
//

export const AddressBar: FC<AddressBarProps> = props => {
  const { address, isAway, isBookmarked, load, fieldRef, children, onGo } = props;
  const [draft, setDraft] = useState<string>();
  const reset = () => setDraft(undefined);

  return (
    <Layout role="none">
      <Toolbar label={t`Page`}>
        <NavigationButtons testID="cosmos-navigation" />
        {load === undefined
          ? <CommandIconButton command={Reload} icon={rotateCw} testID="cosmos-reload" />
          : <CommandIconButton command={StopLoading} icon={x} testID="cosmos-stop" />}
        <Field
          role="none"
          onFocusWithin={hasFocus => {
            if (!hasFocus) {
              reset();
            }
          }}
        >
          {load !== undefined && <LoadingLight share={load} />}
          <TextInput
            ref={fieldRef}
            label={t`Address`}
            placeholder={t`Search or Enter Address`}
            leading={globe}
            variant="light"
            spelling="off"
            value={draft ?? address}
            initialSelection={{ start: 0, end: address.length }}
            testID="cosmos-address"
            onChange={setDraft}
            onSubmit={value => {
              onGo(value);
              reset();
            }}
            onCancel={reset}
          />
        </Field>
        {isAway && <CommandIconButton command={SavedPageAgain} icon={house} testID="cosmos-saved" />}
        <CommandIconButton command={ToggleBookmark} icon={isBookmarked ? bookmarkCheck : bookmarkPlus} testID="cosmos-bookmark" />
        {children}
      </Toolbar>
    </Layout>
  );
};
