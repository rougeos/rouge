import { useState, type FC } from "react";
import { Button, Column, Icon, Row } from "@rouge-kit/components";
import { chevronDown, chevronRight, shieldCheck } from "@rouge-kit/icons";
import { languageTag, select, t, Tr, useLocale } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { appsServiceError, folderAccessWords, isEveryFolder, type AppPermission } from "@rouge-kit/system";
import type { AppAccessController } from "./useAppAccess.ts";
import type { StoreInventoryController } from "./useStoreInventory.ts";

//
// Props.
//

interface ProductAccessProps {
  readonly page: StoreInventoryController["page"];
}

//
// Style.
//

const Layout = tiwi(Column)`
  bg-fill-1
  p-4
  rounded-xl
  corner-continuous
  gap-4
  items-start
`;

const Report = tiwi(Column)`
  w-full
  gap-2
`;

const Label = tiwi(Row)`
  items-center
  gap-2
`;

const Heading = tiwi.text`
  text-[19px]
  leading-6
  text-primary
  font-bold
  whitespace-normal
`;

const Body = tiwi.text`
  text-[14px]
  leading-5
  text-primary
  whitespace-normal
`;

const Meta = tiwi.text`
  text-[13px]
  leading-[18px]
  text-secondary
  whitespace-normal
`;

//
// Component.
//

// Names in a report come from the package. Keep each one on a single logical line.
function field(value: string) {
  return value.replace(/[\p{Cc}\p{Bidi_Control}\p{Zl}\p{Zp}]/gu, "\uFFFD");
}

function unavailable(report: AppAccessController["offered"] | AppAccessController["installed"], reason: string | undefined) {
  switch (report?.kind) {
    case "loading": return t`Checking permissions…`;
    case "changed": return t`The app changed. Reload this page to check permissions.`;
    case "unknown": return t`The system didn’t return a complete permission report.`;
    case "failed": {
      switch (appsServiceError(report.error)) {
        case "Offline": return t`Connect to the internet to check permissions.`;
        case "SourceDown": return t`A source didn’t respond. Try again later.`;
        case "BadSignature": return t`The system couldn’t verify a source’s signature.`;
      }
      break;
    }
  }
  switch (reason) {
    case "not-given": return t`The source didn’t supply permission information.`;
    case "not-readable": return t`The package’s permissions couldn’t be read.`;
    case "too-many": return t`The package’s permission report is too large to show.`;
    case "rules-not-readable": return t`The system’s permission rules couldn’t be read.`;
    case "answers-not-readable": return t`Your permission choices couldn’t be read.`;
    default: return t`Permission information is unavailable.`;
  }
}

function permissionName({ kind, name }: AppPermission) {
  if (kind === "share" && name === "network") {
    return t`Network — Connect to the internet and local devices.`;
  }
  if (kind === "socket") {
    switch (name) {
      case "wayland": return t`Display — Show windows on your desktop.`;
      case "pulseaudio": return t`Audio — Connect to the sound server.`;
      case "session-bus": return t`Access the entire session bus`;
      case "system-bus": return t`Access the entire system bus`;
    }
  }
  if (kind === "device") {
    switch (name) {
      case "dri": return t`Graphics — Use graphics hardware to draw on screen.`;
      case "all": return t`All devices`;
    }
  }
  if (kind === "folder") {
    switch (name) {
      case "home": return t`Files folder`;
      case "host": return t`Host files`;
      case "xdg-pictures": return t`Pictures folder`;
    }
  }
  const identifier = field(name);
  return t`${select(kind, {
    share: "Shared resource", socket: "Socket", device: "Device", feature: "Feature", folder: "Files",
    session_name: "Session bus", system_name: "System bus", accessibility_name: "Accessibility bus",
    policy: "Policy", usb: "USB device", other: "Unrecognized permission",
  })} — ${identifier}`;
}

// Look lists the package's requests separately from the first-start questions.
// Match only the names behind those questions (Flatpak patches 0014 and 0018).
function isPendingRequest({ kind, name, level }: AppPermission, questions: readonly string[]) {
  if (kind === "folder" && questions.includes("files")) {
    if (name === "home" || name === "host" || name === "host-root" || /^~\/[^.]/.test(name)) {
      return true;
    }
    return [
      "xdg-desktop", "xdg-documents", "xdg-download", "xdg-music", "xdg-pictures",
      "xdg-public-share", "xdg-templates", "xdg-videos", "/home", "/var/home", "/media", "/run/media", "/mnt",
    ].some(root => name === root || name.startsWith(`${root}/`));
  }
  if (level !== "talk" && level !== "own") {
    return false;
  }
  // A wildcard can trigger the question, but the wider bus request stays refused.
  return (kind === "session_name" && name === "org.freedesktop.Notifications" && questions.includes("notifications")) ||
    (kind === "system_name" && name === "org.freedesktop.PolicyKit1" && questions.includes("reauthentication"));
}

export const ProductAccess: FC<ProductAccessProps> = props => {
  const { page } = props;
  const { language } = useLocale();
  const [isExpanded, setExpanded] = useState(false);
  const alternatives = new Intl.ListFormat(languageTag(language), { type: "disjunction" });

  function permission(what: AppPermission) {
    const { kind } = what;
    const name = field(what.name);
    const level = what.level === undefined ? undefined : field(what.level);
    const isBusName = kind === "session_name" || kind === "system_name" || kind === "accessibility_name";
    const conditions = alternatives.format(what.onlyIf.map(condition => {
      if (isExpanded) {
        return field(condition);
      }
      switch (condition) {
        case "has-wayland": return t.string`Wayland is available`;
        case "!has-wayland": return t.string`Wayland is unavailable`;
        default: return field(condition);
      }
    }));
    return (
      <>
        <Body>{permissionName(what)}</Body>
        {level !== undefined && (
          <Meta>{kind === "folder" && level === "read" ? t`Read only`
            : kind === "folder" && level === "write" ? t`Read and write`
            : kind === "folder" && level === "create" ? t`Read, write and create`
            : isBusName && level === "see" ? t`See the service`
            : isBusName && level === "talk" ? t`Communicate with the service`
            : isBusName && level === "own" ? t`Use the service’s name`
            : t`Access level — ${level}`}</Meta>
        )}
        {what.onlyIf.length > 0 && <Meta><Tr>Only when {conditions}</Tr></Meta>}
        {isExpanded && <Meta>{level === undefined ? t`${kind} · ${name}` : t`${kind} · ${name} · ${level}`}</Meta>}
      </>
    );
  }

  const reports = [
    { isInstalled: false, report: page?.offered, isVisible: !!page?.offered || !page?.installed },
    { isInstalled: true, report: page?.access, isVisible: !!page?.installed },
  ];

  // An installed app with nothing to list has no details to open. The page before installing keeps them.
  const hasDetails = reports.some(({ isInstalled, report, isVisible }) => {
    if (!isVisible || report?.kind !== "done") {
      return false;
    }
    if (!isInstalled) {
      return true;
    }
    const rights = "access" in report.value ? report.value.access : undefined;
    return rights?.kind === "value" && rights.value.gets.length + rights.value.refused.length > 0;
  });

  return (
    <Layout>
      {reports.filter(copy => copy.isVisible).map(({ isInstalled, report }) => {
        const app = report?.kind === "done" ? report.value : undefined;
        const rights = app && ("access" in app ? app.access : app.permissions);
        const grants = rights?.kind === "value" ? rights.value.gets : undefined;
        const visible = isExpanded ? grants : app?.summaryGrants;
        // Software is not told what the person answered an installed app. What the service gives
        // it is what this build asks for, as before it was installed, not what it has now.
        const isUntold = !!app && "access" in app && app.isFirstStart.kind === "missing" &&
          app.isFirstStart.reason === "not-known";
        const pending = app?.asks.kind === "value" &&
          ("permissions" in app || isUntold || (app.isFirstStart.kind === "value" && app.isFirstStart.value))
          ? [...new Set(app.asks.value)] : [];
        // What the offered build asks of the person's folders, where Look lists them. Left out, or
        // `not-known`, the question below keeps speaking of all of them.
        const requested = app && "permissions" in app && pending.includes("files") && app.folders !== "not-known"
          ? app.folders : undefined;
        const folders = requested && folderAccessWords(requested);
        const remaining = pending.filter(word => !folders || word !== "files");
        // For an installed app the sentence names only what the image asks about
        // (os/services/answers/words), so that it is true of each one.
        const named = isUntold
          ? remaining.filter(word => ["files", "microphone", "notifications", "reauthentication"].includes(word)) : remaining;
        const questions = named.length > 0 && new Intl.ListFormat(languageTag(language), { type: isUntold ? "unit" : "conjunction" }).format(named.map(word => {
          switch (word) {
            case "notifications": return t.string`notifications`;
            case "files": return isUntold ? t.string`files in your folders`
              : isInstalled ? t.string`files` : t.string`seeing and changing files in your folders`;
            case "camera": return t.string`camera`;
            case "microphone": return isUntold ? t.string`the microphone` : t.string`microphone`;
            case "reauthentication": return isUntold ? t.string`the computer’s check that it’s you`
              : t.string`letting the computer confirm it’s you`;
            case "location": return t.string`location`;
            default: return field(word);
          }
        }));
        const source = app && field(app.source);
        const branch = app && field(app.branch);
        const commit = app && field(app.commit);

        return (
          <Report key={isInstalled ? "installed" : "offered"}>
            <Label>
              <Icon icon={shieldCheck} size={19} className="text-primary" />
              <Heading role="heading">{!isInstalled ? t`Permission Requests`
                : app && !isUntold ? t`Current Access` : t`Permissions`}</Heading>
            </Label>
            {folders && (
              <Column>
                <Body>{folders.sentence}</Body>
                {folders.names !== undefined && <Body>{folders.names}</Body>}
                <Meta>{isEveryFolder(requested)
                  ? t`You decide whether to allow access to all your folders when you first open the app.`
                  : t`You decide whether to allow this when you first open the app.`}</Meta>
              </Column>
            )}
            {/* The page's head names an installed app's source already. */}
            {app && (isExpanded || (!isInstalled && !folders)) && (
              <Meta>{isInstalled ? t`Installed from ${source} · ${branch}` : t`Package from ${source} · ${branch}`}</Meta>
            )}
            {isExpanded && app && <Meta><Tr>Build {commit}</Tr></Meta>}
            {rights?.kind !== "value" ? (
              <Body role="status">
                {!page ? t`Checking permissions…`
                  : !isInstalled && page.isLookDeferred ? t`Reload this page to check the package’s permissions online.`
                  : !isInstalled && page.source?.isOn === false ? t`This source is turned off.`
                  : unavailable(report, rights?.reason)}
              </Body>
            ) : (
              <>
                {(!folders || rights.value.gets.length > 0) && <Meta>{!rights.value.gets.length ? isUntold ? t`This app has no access without asking you.`
                  : t`No access without asking. The app may request access as you use it.`
                  : isInstalled ? t`This version has the following access without asking. It may ask for more as you use it.`
                  : t`This version would have the following access without asking. It may ask for more as you use it.`}</Meta>}
                {app?.hasRequests === false && !isUntold && <Body><Tr>This package lists no permission requests for automatic access.</Tr></Body>}
                {visible?.map(({ what, from, isAsked }, index) => (
                  <Column key={index}>
                    {permission(what)}
                    {(!isAsked || from !== "app" || isExpanded) && (
                      <Meta>{isAsked ? t`${select(from, {
                        app: "Requested by the app", image: "System default · Includes requested access",
                        account: "Account setting · Includes requested access", other: "Origin unknown · Includes requested access",
                      })}` : t`Included without a request · ${select(from, {
                        image: "System default", account: "Account setting", other: "Origin unknown",
                      })}`}</Meta>
                    )}
                  </Column>
                ))}
                {grants && visible && grants.length > visible.length && <Meta><Tr>Shared appearance files · Read only</Tr></Meta>}
                {rights.value.refused.map(({ what, part }, index) => {
                  const isPending = (!isInstalled || isUntold) && part.length === 0 && isPendingRequest(what, pending);
                  // What an installed app gets of a request may stand above already.
                  const isListed = isUntold && part.length > 0 &&
                    part.every(item => visible?.some(grant => JSON.stringify(grant.what) === JSON.stringify(item)));
                  if ((isPending || isListed) && !isExpanded) {
                    return undefined;
                  }
                  return (
                    <Column key={index}>
                      <Meta>{isPending ? t`Requested by the app` : part.length ? t`Partially Allowed` : t`Request Refused`}</Meta>
                      {permission(what)}
                      {part.length > 0 && (
                        <>
                          <Meta><Tr>Only the following access is allowed</Tr></Meta>
                          {part.map((item, key) => <Column key={key}>{permission(item)}</Column>)}
                        </>
                      )}
                    </Column>
                  );
                })}
              </>
            )}
            {questions && (isUntold
              ? <Body><Tr>It asks you first before it uses: {questions}.</Tr></Body>
              : <Body><Tr>When you open the app, you’ll be asked about {questions}.</Tr></Body>)}
            {/* Settings has a page for these two answers and for no other yet. */}
            {isUntold && (pending.includes("microphone") || pending.includes("reauthentication")) && (
              <Meta>
                {!pending.includes("reauthentication")
                  ? t`What you answer about the microphone is in Settings, under App Permissions.`
                  : !pending.includes("microphone")
                    ? t`What you answer about confirming it’s you is in Settings, under App Permissions.`
                    : t`What you answer about the microphone and confirming it’s you is in Settings, under App Permissions.`}
              </Meta>
            )}
          </Report>
        );
      })}
      {hasDetails && (
        <Button isBare icon={isExpanded ? chevronDown : chevronRight} onPress={() => setExpanded(!isExpanded)}>
          {isExpanded ? t`Hide Permission Details` : t`Show Permission Details`}
        </Button>
      )}
    </Layout>
  );
};
