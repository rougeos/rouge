// One app's page, one step in from the list of apps: everything about that app in one place (D143:
// "one obvious place to change their mind"). What it can use (camera, microphone, your files,
// notifications), whether it opens at sign-in or keeps running (D85, D173: never unseen), its
// size, and at the bottom, apart, the actions that remove something. The same switches are
// shown by kind in Privacy & Security: one truth, two ways in.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { appWindow } from "@rouge-kit/icons";
import { Column } from "@rouge-kit/components";
import type { Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { useSystem } from "./useSystem.ts";
import { FormGroup } from "./formGroup.tsx";
import { PersonCard } from "./personCard.tsx";
import { SettingRow } from "./settingRow.tsx";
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
  const own = (id: string) => `${id}@${app.id}`;
  const start: Record<string, SettingValue> = {
    "app.camera": app.camera === true, "app.microphone": app.microphone === true, "app.files": "All Your Files", "app.notifications": app.id !== "music",
    "app.signIn": app.opensAtSignIn === true, "app.background": app.isBackground === true,
  };
  const merged = new Map(values);
  Object.entries(start).forEach(([id, v]) => { if (!merged.has(own(id))) { merged.set(own(id), v); } });

  const groups: readonly { readonly title: string | undefined; readonly footnote?: string; readonly items: readonly Setting[] }[] = [
    { title: strings.appAccess, items: [
      { id: own("app.camera"), title: "Camera", control: { kind: "switch", value: false } },
      { id: own("app.microphone"), title: strings.appMicrophone, control: { kind: "switch", value: false } },
      { id: own("app.files"), title: "Your Files", control: { kind: "select", value: "All Your Files", options: ["All Your Files", "Only What You Choose", "None"] } },
      { id: own("app.notifications"), title: strings.appNotifications, control: { kind: "switch", value: true } },
    ] },
    { title: strings.appStart, footnote: "An app that keeps running shows its icon in the menu bar, so it is never running unseen.", items: [
      { id: own("app.signIn"), title: strings.appSignIn, control: { kind: "switch", value: false } },
      { id: own("app.background"), title: strings.appBackground, control: { kind: "switch", value: false } },
    ] },
    { title: undefined, items: [
      { id: own("app.size"), title: strings.appSize, control: { kind: "info", value: app.size } },
      { id: own("app.reset"), title: "Reset", description: "Its data goes back to new. Your own files stay.", control: { kind: "button", label: strings.appReset } },
      { id: own("app.uninstall"), title: "Uninstall", control: { kind: "button", label: "Uninstall…", isDestructive: true } },
    ] },
  ];

  return (
    <Layout role="group" aria-label={app.name} testID={testID}>
      <PersonCard name={app.name} lines={[app.size]} initials={undefined} tile={{ icon: appWindow, hue: "indigo" }} action={undefined} testID={`${testID}-card`} />
      {groups.map((g, gi) => (
        <FormGroup key={gi} title={g.title} footnote={g.footnote} testID={`${testID}-g${gi}`}>
          {g.items.map((s, i) => (
            <SettingRow key={s.id} setting={s} values={merged} isFirst={i === 0} isMarked={s.id.split("@")[0] === markedId} testID={`${testID}-${s.id.split("@")[0]}`}
              onChange={onChange} onOpenApp={() => {}} />
          ))}
        </FormGroup>
      ))}
    </Layout>
  );
};
