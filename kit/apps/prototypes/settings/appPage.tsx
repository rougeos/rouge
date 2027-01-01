// One app's page, one step in from the list of apps: everything about that app in one place (D143:
// "one obvious place to change their mind"). Its own settings first, where it has any (D578). What it can use (camera, microphone, your files,
// notifications), whether it opens at sign-in, its size under its name, and at the bottom, apart,
// the actions that remove something. No switch to keep it running (owner, 2026-12-30: an app runs
// only with a window or a status icon). The same switches are
// shown by kind in Privacy: one truth, two ways in.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { appWindow } from "@rouge-kit/icons";
import { Column, Section, SectionRow } from "@rouge-kit/components";
import { SETTINGS, type Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { useSystem } from "./useSystem.ts";
import { AreaTile } from "./areaTile.tsx";
import { AppPicture } from "./appPicture.tsx";
import { SettingRow } from "./settingRow.tsx";
import { AppSettings } from "./appSettings.tsx";
import { FilesRow } from "./filesRow.tsx";
import { useFolderAccess } from "./useFolderAccess.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface AppPageProps {
  readonly appId: string;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly markedId: string | undefined;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-6
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-3
  pb-8
`;

//
// Component.
//

export const AppPage: FC<AppPageProps> = props => {
  const { appId, values, markedId, testID, onChange } = props;
  const app = useSystem().apps.find((a) => a.id === appId)!;
  const folders = useFolderAccess(appId);
  const ownSettings = SETTINGS.filter((p) => p.setting.app === appId).map((p) => p.setting);
  const own = (id: string) => `${id}@${app.id}`;
  const start: Record<string, SettingValue> = {
    "app.camera": app.camera === true, "app.microphone": app.microphone === true, "app.notifications": app.notifications ?? app.id !== "music",
    "app.signIn": app.opensAtSignIn === true,
  };
  const merged = new Map(values);
  Object.entries(start).forEach(([id, v]) => { if (!merged.has(own(id))) { merged.set(own(id), v); } });

  const groups: readonly { readonly title: string | undefined; readonly items: readonly Setting[] }[] = [
    { title: strings.appAccess, items: [
      { id: own("app.camera"), title: "Camera", control: { kind: "switch", value: false } },
      { id: own("app.microphone"), title: strings.appMicrophone, control: { kind: "switch", value: false } },
      // Drawn by FilesRow; only an app that asks for files has it.
      ...(folders.asks == null ? [] : [{ id: own("app.files"), title: strings.yourFiles, control: { kind: "custom" } } as const]),
      { id: own("app.notifications"), title: strings.appNotifications, control: { kind: "switch", value: true } },
    ] },
    { title: strings.appStart, items: [
      { id: own("app.signIn"), title: strings.appSignIn, control: { kind: "switch", value: false } },
    ] },
    { title: undefined, items: [
      { id: own("app.reset"), title: "Reset", description: "Its data goes back to new. Your own files stay.", control: { kind: "button", label: strings.appReset } },
      ...(app.isOfSystem ? [] : [{ id: own("app.uninstall"), title: "Uninstall", control: { kind: "button", label: "Uninstall…", isDestructive: true } } as const]),
    ] },
  ];

  return (
    <Layout role="group" aria-label={app.name} testID={testID}>
      <Section testID={`${testID}-card`}>
        <SectionRow label={app.name} detail={app.size} picture={app.icon == null ? <AreaTile icon={appWindow} hue="indigo" size="large" /> : <AppPicture app={app.icon} size="large" />} testID={`${testID}-card-row`} />
      </Section>
      {ownSettings.length > 0 ? (
        <AppSettings appId={app.id} appName={app.name} settings={ownSettings} values={values} markedId={markedId} testID={`${testID}-own`} onChange={onChange} />
      ) : null}
      {groups.map((g, gi) => (
        <Section key={gi} title={g.title} testID={`${testID}-g${gi}`}
          note={folders.isForNextStart && g.items.some((s) => s.id === own("app.files")) ? strings.folderNextStart(app.name) : undefined}>
          {g.items.map((s) => s.id === own("app.files") ? (
            <FilesRow key={s.id} asks={folders.asks!} choice={folders.choice} isAllHeld={folders.isAllHeld} isMarked={markedId === "app.files"}
              testID={`${testID}-app.files`} onChange={folders.onChoose} />
          ) : (
            <SettingRow key={s.id} setting={s} values={merged} isMarked={s.id.split("@")[0] === markedId} testID={`${testID}-${s.id.split("@")[0]}`}
              onChange={onChange} onOpenApp={() => {}} />
          ))}
        </Section>
      ))}
    </Layout>
  );
};
