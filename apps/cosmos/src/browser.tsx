// Live engine trial (T503) using the tab positions and profiles from the T2058 preview.
import { useRef, useState, type FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Button, Column, Icon, IconButton, JoinedButtons, Menu, Row, SegmentedControl, TextInput, Toolbar, WindowContent, WindowFrame } from "@rouge-kit/components";
import { briefcase, chevronLeft, chevronRight, globe, house, panelLeft, panelTop, rotateCw, x } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { native, Window, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView } from "@rouge-kit/web";
import { BrowserCommands } from "./browserCommands.tsx";
import { COSMOS_KEYMAP, COSMOS_MENUS, OpenLocation } from "./commands.ts";
import { useBrowser, type Profile } from "./useBrowser.ts";

//
// Constants.
//

// The app ends with its only window.
const onClose = () => {};

// What a page never takes, beside Close Window and Quit.
const KEPT_FROM_PAGES = [OpenLocation] as const;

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

const Layout = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Side = tiwi(Column)`
  shrink-0
  w-[224px]
  px-3
  pt-4
  pb-3
`;

const Footer = tiwi(Row)`
  items-center
  gap-1
  text-primary
`;

const Space = tiwi.view`
  flex-1
`;

const Content = tiwi(Column)`
  min-h-0
  flex-1
`;

const Bar = tiwi(Row)`
  shrink-0
  h-11
  px-2
  items-center
`;

const Tab = tiwi(Row)`
  items-center
  gap-2
  px-2
  h-8
  w-[190px]
  rounded-lg
  corner-continuous
  bg-surface-1
  dark:bg-fill-3
  shadow-xs
`;

const PageTitle = tiwi.text`
  flex-1
  text-sm
  text-primary
  truncate-fade
  inactive:text-secondary-material
`;

//
// Component.
//

export const Browser: FC<BrowserProps> = props => {
  const { defaultAddress, testID } = props;
  const registry = useCommandRegistry(COSMOS_KEYMAP, COSMOS_MENUS);
  const [position, setPosition] = useState<"left" | "top">("top");
  const [selected, setSelected] = useState<Profile>("personal");
  const isTop = position === "top";
  const { page, state, idleAddress, isInitiallyBlank, visit, back, forward, reload, stop } = useBrowser(defaultAddress, selected);
  const { title, isLoading, canGoBack, canGoForward } = state;
  const [draft, setDraft] = useState<string>();
  const [isInvalid, setInvalid] = useState(false);
  const name = t`Cosmos`;
  const pageTitle = title || name;
  const address = useRef<HostNode>(null);
  // As Find does in a search field: the address takes the keyboard with its words selected.
  const openLocation = () => {
    if (!address.current) return;
    native.focus(address.current);
    native.edit(address.current, "selectAll");
  };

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

  const selectProfile = (next: Profile) => {
    edit(undefined);
    setSelected(next);
  };
  const profiles = [
    { value: "personal", label: t.string`Personal`, icon: house },
    { value: "studio", label: t.string`Studio`, icon: briefcase },
  ] as const;
  const current = selected === "personal" ? profiles[0] : profiles[1];
  const switcher = (
    <Menu
      label={t`Switch Profile`}
      testID={`${testID}-profile-${selected}`}
      trigger={
        <Button icon={current.icon} label={t`Switch Profile, ${current.label}`}>
          {current.label}
        </Button>
      }
      entries={profiles.map(item => ({
        value: item.value, label: item.label, icon: item.icon, isChecked: item === current,
      }))}
      onAction={value => {
        if (value === "personal" || value === "studio") {
          selectProfile(value);
        }
      }}
    />
  );
  const tab = (
    <Tab role="tab" aria-selected testID={`${testID}-tab`}>
      <Icon icon={globe} />
      <PageTitle role="heading" testID={`${testID}-title`}>{pageTitle}</PageTitle>
    </Tab>
  );

  return (
    <Window title={pageTitle} isLoading={isLoading} onClose={onClose}>
      <CommandWindow registry={registry} keptFromPages={KEPT_FROM_PAGES}>
        <BrowserCommands
          canGoBack={canGoBack}
          canGoForward={canGoForward}
          isLoading={isLoading}
          onOpenLocation={openLocation}
          onBack={back}
          onForward={forward}
          onReload={reload}
          onStop={stop}
        />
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
              {isTop && switcher}
              <Address role="none" onFocusWithin={hasFocus => { if (!hasFocus) { edit(undefined); } }}>
                <TextInput
                  ref={address}
                  label={t`Address`}
                  value={draft ?? idleAddress}
                  placeholder={t`Search or Enter Address`}
                  variant="light"
                  error={isInvalid ? t`Enter a web address or words to search for. File paths, other kinds of links, very long text and addresses with a username or password are never sent.` : undefined}
                  spelling="off"
                  shouldAutoFocus={isInitiallyBlank}
                  leading={globe}
                  testID={`${testID}-address`}
                  onChange={edit}
                  onSubmit={submit}
                  onCancel={() => edit(undefined)}
                />
              </Address>
              <SegmentedControl
                label={t`Tab Position`}
                options={[{ value: "left", icon: panelLeft, label: t`Left` }, { value: "top", icon: panelTop, label: t`Top` }]}
                value={position}
                testID={`${testID}-position`}
                onChange={setPosition}
              />
            </Toolbar>
          }
        >
          <Layout role="none">
            {!isTop && (
              <Side role="navigation" aria-label={t`Profiles and Tabs`} testID="left-tabs">
                {tab}
                <Space role="none" />
                <Footer role="group" aria-label={t`Switch Profile`}>
                  {switcher}
                  <Space role="none" />
                  <IconButton
                    icon={chevronLeft}
                    label={t`Previous Profile`}
                    isDisabled={selected === "personal"}
                    testID={`${testID}-previous-profile`}
                    onPress={() => selectProfile("personal")}
                  />
                  <IconButton
                    icon={chevronRight}
                    label={t`Next Profile`}
                    isDisabled={selected === "studio"}
                    testID={`${testID}-next-profile`}
                    onPress={() => selectProfile("studio")}
                  />
                </Footer>
              </Side>
            )}
            <Content role="none">
              {isTop && <Bar role="tablist" aria-label={t`Tabs`} testID="top-tabs">{tab}</Bar>}
              <WindowContent isAlone={isTop}>
                {/* Reattach a fresh viewer to the existing page on each change of layout or profile. */}
                <WebView key={`${position}-${selected}`} page={page} testID={`${testID}-page`} />
              </WindowContent>
            </Content>
          </Layout>
        </WindowFrame>
      </CommandWindow>
    </Window>
  );
};
