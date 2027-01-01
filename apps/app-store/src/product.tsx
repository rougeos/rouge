import { useState, type FC } from "react";
import { AppIcon, Button, Column, Icon, Link, Pressable, ProgressBar, Row, Select } from "@rouge-kit/components";
import { chevronDown, chevronRight, shieldCheck } from "@rouge-kit/icons";
import { formatSize, t, Tr } from "@rouge-kit/intl";
import { Image, type ImageSource } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { FlatPortDetails } from "./flatPortDetails.tsx";
import { ProductAccess } from "./productAccess.tsx";
import { JobNotice } from "./jobNotice.tsx";
import { stageName } from "./stageName.ts";
import { SettledButton } from "./settledButton.tsx";
import { categories } from "./categories.ts";
import { type LiveMarket, type Listing, type Action, type Stage, type State, type Selection } from "./useMarket.ts";

//
// Props.
//

interface ProductProps {
  readonly app: Listing;
  readonly live?: LiveMarket;
  readonly state?: State;
  readonly isCompact: boolean;
  readonly isSample: boolean;
  readonly stage?: Stage;
  /** 0 to 100 while downloading. */
  readonly percent?: number;
  readonly isGroupUpdate: boolean;
  readonly screenshots: readonly ImageSource[];
  readonly onChooseSource: (selection: Selection) => void;
  readonly onPublisher: (name: string) => void;
  readonly onEnlarge: (index: number) => void;
  readonly onChange: (action: Action) => void;
}

//
// Style.
//

// Both sides of the header start at its top and are as tall as the icon at the least, so that
// the title stays where it is when what is said beside it grows.
const Header = tiwi(Row)`
  items-start
  gap-4
`;

const Identity = tiwi(Column)`
  flex-1
  min-w-0
  min-h-[84px]
  justify-center
  gap-1
`;

const Name = tiwi.text`
  text-[27px]
  leading-8
  text-primary
  font-bold
  truncate
`;

const Tagline = tiwi.text`
  text-[15px]
  leading-5
  text-primary
  truncate
`;

const Meta = tiwi.text`
  text-[13px]
  leading-[18px]
  text-secondary
  whitespace-normal
`;

const Action = tiwi(Column)`
  items-end
  gap-2
  shrink-0
  min-h-[84px]
  justify-center
  max-w-[280px]
`;

const Working = tiwi(Column)`
  w-[200px]
  items-end
  gap-1
`;

const Controls = tiwi(Row)`
  items-center
  gap-2
`;

const Shots = tiwi(Row)`
  gap-4
  w-full
`;

const Shot = tiwi(Pressable)`
  group
  flex
  flex-1
  min-w-0
  rounded-xl
  corner-continuous
  overflow-hidden
  focus-visible:ring-2
  ring-focus-ring
  ${{ compact: { yes:"h-[160px]", no:"h-[216px]" } }}
`;

const Picture = tiwi(Image)`
  w-full
  h-full
`;

const Shade = tiwi.view`
  absolute
  inset-0
  group-active:bg-scrim
`;

const Topic = tiwi(Column)`
  gap-2
  items-start
  w-full
`;

const Heading = tiwi.text`
  text-[19px]
  leading-6
  text-primary
  font-bold
`;

const Body = tiwi.text`
  text-[14px]
  leading-5
  text-primary
  whitespace-normal
`;

const Access = tiwi(Column)`
  bg-fill-1
  p-4
  rounded-xl
  corner-continuous
  gap-2
  items-start
`;

const Label = tiwi(Row)`
  items-center
  gap-2
`;

//
// Component.
//

export const Product: FC<ProductProps> = props => {
  const { app, live, state, isCompact, isSample, stage, percent, isGroupUpdate, screenshots, onChooseSource, onPublisher, onEnlarge, onChange } = props;
  const [isExpanded, setExpanded] = useState(false);
  const isInstalled = state === "installed" || state === "ready" || state === "new";
  const { name, publisher } = app;
  const page = live?.store.page;
  const offer = page?.offered?.kind === "done" ? page.offered.value : undefined;
  const actions = live?.actions;
  const choices = page?.installed || actions?.reservation ? undefined : page?.choices;
  const chosen = choices?.status === "selected" ? page?.source?.name : undefined;
  const canChoose = !!choices && choices.available.length > (chosen ? 1 : 0);
  const missing = page?.selection.offer
    ? choices?.unavailable.find(source => source.name === page.selection.offer?.source)
    : choices?.unavailable[0];
  const missingSource = missing?.title || missing?.name;
  // Said beside the button, with Try Again in the button's place (T3094).
  const isNotInstalled = actions?.request?.kind === "install" &&
    (!app.source || actions.request.build.source === app.source) && (actions.job?.step === "failed" ||
      actions.request.reply.kind === "failed" || actions.request.reply.kind === "notSent");
  const downloadSize = offer && formatSize(offer.download);
  const diskSize = offer && formatSize(offer.disk);
  const installedSize = page?.installed && formatSize(page.installed.disk);
  return (
    <>
      <Header>
        <AppIcon icon={app.icon} size={84} />
        <Identity>
          <Name role="heading">{app.name}</Name>
          {!!app.summary && <Tagline>{app.summary}</Tagline>}
          {canChoose ? (
            <Controls role="group" aria-label={t`App source`}>
              <Meta><Tr>Source</Tr></Meta>
              <Select label={t`App source`} value={chosen ?? ""} testID="software-source"
                isDisabled={!!stage || !!actions?.request?.isPending}
                options={[
                  ...(!chosen ? [{ value: "", label: t`Choose a Source`, isDisabled: true }] : []),
                  ...choices.available.map(row => ({ value: row.source, label: row.origin.title || row.source })),
                ]}
                onChange={value => {
                  const row = choices.available.find(item => item.source === value);
                  const selection = row && choices.choose(row);
                  if (selection) onChooseSource(selection);
                }} />
            </Controls>
          ) : live && publisher && (!choices || chosen) && <Meta>{t`Source: ${publisher}`}</Meta>}
          {!live && publisher && (
            <Meta>
              <Link label={t`See all apps by ${publisher}`} onPress={() => onPublisher(publisher)}>{publisher}</Link>
            </Meta>
          )}
        </Identity>
        <Action>
          {actions ? (
            <>
              {app.isSystem && <Meta><Tr>System App</Tr></Meta>}
              {stage && (
                <Working>
                  <Controls>
                    <Tagline role="status">{stageName(stage)}</Tagline>
                    {stage === "downloading" && percent !== undefined && <Meta>{t`${percent}%`}</Meta>}
                  </Controls>
                  <ProgressBar label={stageName(stage)}
                    value={stage === "downloading" && percent !== undefined ? percent / 100 : undefined} />
                </Working>
              )}
              {isNotInstalled && <JobNotice controller={actions} isStillOpen={false} isUpToDate={false} />}
              {actions.install && (
                // Back after a Cancel, it stands where that was.
                <SettledButton testID="software-install" variant="primary" size="large" isPill
                  isInPlaceOfAnother={!!actions.request?.cancelReply}
                  onPress={actions.install}>{isNotInstalled ? <Tr>Try Again</Tr> : <Tr>Install</Tr>}</SettledButton>
              )}
              {actions.cancel && <SettledButton isInPlaceOfAnother onPress={actions.cancel}><Tr>Cancel</Tr></SettledButton>}
              {(actions.remove || actions.update) && (
                <Controls role="group" aria-label={t`Manage ${name}`}>
                  {actions.remove && <Button size="large" onPress={() => onChange("remove")}><Tr>Remove…</Tr></Button>}
                  {actions.update && <Button variant="primary" size="large" onPress={actions.update}><Tr>Update</Tr></Button>}
                </Controls>
              )}
            </>
          ) : app.isSystem ? <Meta><Tr>System App</Tr></Meta>
            : !isSample ? undefined
            : stage ? (
              <>
                <Tagline role="status">{stage === "installing" ? t`Installing…` : stage === "downloading" ? t`Downloading…` : stage === "preparing" ? t`Preparing…` : t`Waiting…`}</Tagline>
                {stage !== "installing" && !isGroupUpdate &&
                  <SettledButton isInPlaceOfAnother onPress={() => onChange("cancel")}><Tr>Cancel</Tr></SettledButton>}
              </>
            ) : state === "blocked" ? <Tagline><Tr>Install Unavailable</Tr></Tagline>
            : isInstalled ? (
              <Controls role="group" aria-label={t`Manage ${name}`}>
                <Button size="large" onPress={() => onChange("remove")}><Tr>Remove…</Tr></Button>
                {state === "new" && (
                  <Button variant="primary" size="large" onPress={() => onChange("start")}><Tr>Update</Tr></Button>
                )}
              </Controls>
            ) : (
              <>
                <Button variant="primary" size="large" isPill onPress={() => onChange("start")}><Tr>Install</Tr></Button>
                {app.size && <Meta>{t`${app.size} MB`}</Meta>}
              </>
            )}
        </Action>
      </Header>
      {actions?.reservation ? (
        <Body role="status">{actions.reservation === "app"
          ? t`This app comes with the system and can’t be installed separately.`
          : t`This app or a component it needs comes with the system and can’t be installed separately.`}</Body>
      ) : actions && !isNotInstalled && (!actions.request || !app.source || actions.request.build.source === app.source) &&
        <JobNotice controller={actions} isStillOpen={!!live?.isRemovedButOpen} isUpToDate={false} />}
      {actions?.installSource === "changed" && <Body role="status"><Tr>The source changed since you chose this app. Check the installed copy in Library.</Tr></Body>}
      {choices?.status === "lost" && (
        <Body role="status">{canChoose
          ? t`The offer you chose is no longer available. Choose a source to continue.`
          : t`The offer you chose is no longer available. Try again later.`}</Body>
      )}
      {choices?.status === "pending" && missingSource && (
        <Body role="status">{canChoose
          ? t`${missingSource} is temporarily unavailable. Try again later or choose another source.`
          : t`${missingSource} is temporarily unavailable. Try again later.`}</Body>
      )}
      {choices?.status === "choose" && !canChoose && (
        <Body role="status"><Tr>No source currently offers this app.</Tr></Body>
      )}
      {live && page && !choices && !page.selection.offer && !page.installed && !actions?.request &&
        <Body role="status"><Tr>This app is no longer installed.</Tr></Body>}
      {offer?.can === "OtherSource" && <Body role="status"><Tr>You have this app from another source. Manage it in Library.</Tr></Body>}
      {offer?.can === "NoRuntime" && <Body role="status"><Tr>A required runtime is unavailable.</Tr></Body>}
      {offer?.can === "not-known" && !actions?.reservation &&
        <Body role="status"><Tr>This app can’t be installed right now.</Tr></Body>}
      {state === "blocked" && <Body role="status"><Tr>Software couldn’t verify this app’s signature. Nothing was installed.</Tr></Body>}
      {state === "ready" && <Body role="status"><Tr>Quit and reopen the app to use the update.</Tr></Body>}
      {state === "new" && !stage && <Body role="status"><Tr>An update is available.</Tr></Body>}
      {state === "installed" && <Body role="status"><Tr>Installed. Find this app in your Library.</Tr></Body>}
      {state === "removed" && !stage && <Body role="status"><Tr>App removed.</Tr></Body>}
      {!!screenshots.length && (
        <Shots>
          {screenshots.map((source, index) => {
            const number = index + 1;
            return (
              <Shot key={index} label={t`Enlarge screenshot ${number} of ${name}`}
                $compact={isCompact ? "yes" : "no"} onPress={() => onEnlarge(index)}>
                <Picture source={source} fit="cover" isDecorative />
                <Shade role="none" />
              </Shot>
            );
          })}
        </Shots>
      )}
      {app.description && (
        <Topic>
          <Heading role="heading"><Tr>About</Tr></Heading>
          <Body>{app.description}</Body>
          {app.version && <Meta>{t`Version ${app.version}`}</Meta>}
        </Topic>
      )}
      {live && app.flatport && <FlatPortDetails validation={app.flatport} />}
      {live && !live.store.canManage && chosen && (
        <Body role="status"><Tr>This version of Software lets you browse apps but can’t install them.</Tr></Body>
      )}
      {live ? live.store.canManage && (!choices || chosen) && <ProductAccess page={page} /> : <Access>
        <Label>
          <Icon icon={shieldCheck} size={19} className="text-primary" />
          <Heading role="heading">{app.isSystem ? t`How This App Runs` : t`Permission Requests`}</Heading>
        </Label>
        {app.isSystem ? <Body><Tr>Files opens the folders in your Files folder and can keep running after you close its window.</Tr></Body>
          : !app.requests ? <Body><Tr>Permission information is unavailable.</Tr></Body>
          : !app.requests.length ? <Body><Tr>This package lists no permission requests.</Tr></Body> : (
          <>
            <Meta><Tr>These are requests. You decide what to allow when you first open the app.</Tr></Meta>
            {app.requests.map(item => (
              <Body key={item}>
                {item === "shared=network;" ? t`Network — Connect to the internet and local devices.`
                  : item === "devices=dri;" ? t`Graphics — Use graphics hardware to draw on screen.`
                  : item === "sockets=wayland;" ? t`Display — Show windows on your desktop.`
                  : item === "sockets=pulseaudio;" ? t`Audio — Play and record sound.`
                  : item === "filesystems=home;" ? t`Files — Read and change everything in your Files folder.`
                  : item === "filesystems=xdg-pictures:ro;" ? t`Pictures — Read photos in your Pictures folder.`
                  : t`Additional request — See Details for the exact declaration.`}
              </Body>
            ))}
          </>
        )}
      </Access>}
      <Topic>
        <Button icon={isExpanded ? chevronDown : chevronRight} isBare onPress={() => setExpanded(!isExpanded)}><Tr>Details</Tr></Button>
        {isExpanded && <>
          {!live && <Body>{categories[app.category].label}</Body>}
          {live && app.source && <Meta>{t`Source ID: ${app.source}`}</Meta>}
          {offer?.developer.kind === "value" && <Meta>{t`Developer: ${offer.developer.value}`}</Meta>}
          {offer && <Meta>{t`Branch: ${offer.branch}`}</Meta>}
          {offer && <Meta>{t`App download: up to ${downloadSize}`}</Meta>}
          {offer && <Meta>{t`App size on disk: ${diskSize}`}</Meta>}
          {page?.installed && <Meta>{t`Installed size: ${installedSize}`}</Meta>}
          {!app.description && app.version && <Meta>{t`Version ${app.version}`}</Meta>}
          <Meta>{app.id}</Meta>
          {app.license && <Meta>{app.license}</Meta>}
          {app.requests?.map(item => <Meta key={item}>{item}</Meta>)}
        </>}
      </Topic>
    </>
  );
};
