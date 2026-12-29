// Who uses the microphone, for the bar's sign (D87): its controller (kit/docs/app-structure.md).
//
// Only what records counts: one that waits for the person's word hears silence, and one that was refused
// hears nothing. A program of a person whose desktop is not in front is not in the list, and nothing is
// drawn for it: the base takes the devices from that session. "Not known" is said once it has lasted a
// few seconds, and until then what was known last stays: a service that starts again changes nothing,
// and the sign of a program that records does not go. A system that cannot tell draws nothing.
import { useEffect, useRef, useState } from "react";
import { startApp } from "@rouge-kit/apps";
import { t, type Text } from "@rouge-kit/intl";
import { controller, log } from "@rouge-kit/react";
import { apps, deviceUses, useSystemValue, type AppIconFile, type DeviceUse } from "@rouge-kit/system";

//
// Types.
//

export interface Recorder {
  /** The app's id, or what a program that has none calls itself. */
  readonly key: string;
  /** The app's name, or the program's own word of itself, said as such. */
  readonly label: Text;
  /** Its icon, for one that is an app. */
  readonly app: { readonly file: AppIconFile | undefined } | undefined;
  /** Brings it to the front; undefined for a program that is no app. */
  readonly open: (() => void) | undefined;
}

export interface RecordingController {
  readonly state: "quiet" | "recording" | "notKnown";
  /** Each program that records, once. */
  readonly recorders: readonly Recorder[];
  /** What to say aloud as one begins to record: `count` is another for each time. */
  readonly spoken: { readonly count: number; readonly text: Text } | undefined;
}

//
// Constants.
//

const NOT_KNOWN_MS = 5000;

//
// Controller.
//

export const useRecording = controller(function useRecording(): RecordingController {
  const uses = useSystemValue(deviceUses);
  const installed = useSystemValue(apps.names);
  const [isLongUnknown, setIsLongUnknown] = useState(false);
  const [spoken, setSpoken] = useState<RecordingController["spoken"]>();
  const before = useRef<ReadonlySet<string>>(new Set());
  const known = useRef<readonly DeviceUse[]>([]);

  useEffect(() => {
    setIsLongUnknown(false);
    if (uses.kind !== "unknown") {
      return;
    }
    const timer = setTimeout(() => setIsLongUnknown(true), NOT_KNOWN_MS);
    return () => clearTimeout(timer);
  }, [uses.kind]);

  const open = (app: string) => {
    startApp(app).then(
      ({ kind }) => {
        if (kind !== "started" && kind !== "activated") {
          log(`[bar] an app that records did not open: ${kind}`);
        }
      },
      (error: Error) => log(`[bar] an app that records could not be opened: ${error.message}`),
    );
  };

  const recorderOf = ({ app, name }: DeviceUse): Recorder => {
    if (app !== undefined) {
      const names = installed.kind === "value" ? installed.value : undefined;
      return { key: app, label: names?.names.get(app) ?? app, app: { file: names?.icons.get(app) }, open: () => open(app) };
    }
    const label = name ? t`A program that calls itself ${name.text}` : t`A program with no name`;
    return { key: `/${name?.text ?? ""}`, label, app: undefined, open: undefined };
  };

  const isHeld = uses.kind === "unknown" && !isLongUnknown;
  if (!isHeld) {
    known.current = uses.kind === "value" ? uses.value : [];
  }
  const recording = known.current.filter((use) => use.word === "microphone" && use.state === "open");
  const recorders = [...new Map(recording.map((use) => [recorderOf(use).key, recorderOf(use)])).values()];
  const keys = JSON.stringify(recorders.map((one) => one.key));

  useEffect(() => {
    const begun = recorders.find((one) => !before.current.has(one.key));
    before.current = new Set(recorders.map((one) => one.key));
    if (recorders.length === 0) {
      setSpoken(undefined);
    } else if (begun) {
      setSpoken((last) => ({ count: (last?.count ?? 0) + 1, text: t`${begun.label} is using the microphone` }));
    }
  }, [keys]);

  const state = recorders.length > 0 ? "recording" : uses.kind === "unknown" && isLongUnknown ? "notKnown" : "quiet";
  return { state, recorders, spoken };
});
