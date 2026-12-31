import { open, readFile, stat } from "node:fs/promises";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { controller, mayConfirm } from "@rouge-kit/react";
import {
  appearance, current, useSystemValue, wallpaper, watch, write,
  type SystemValue, type WritableSource,
} from "@rouge-kit/system";

//
// Types.
//

export const SETUP_WALLPAPERS = ["Sunset", "Glacier", "Spectrum", "Fog", "Night"] as const;
export type SetupWallpaper = (typeof SETUP_WALLPAPERS)[number];
export type SetupTheme = "automatic" | "light" | "dark";
type Failure = "refused" | "unavailable" | "unknown";
type Choice = "theme" | "wallpaper" | "accent";

export interface SetupAppearanceController {
  readonly theme: SetupTheme;
  /** The picture can be shown while its tile is still being identified. */
  readonly wallpaper: SetupWallpaper | "current" | "gradient" | undefined;
  readonly picture: string | undefined;
  readonly accent: string | undefined;
  readonly isMatching: boolean;
  readonly isAvailable: boolean;
  readonly isSaving: boolean;
  readonly failure: Failure | undefined;
  readonly failedChoice: Choice | undefined;
  readonly canConfirm: boolean;
  readonly onTheme: (theme: SetupTheme) => void;
  readonly onWallpaper: (name: SetupWallpaper) => void;
  readonly onAccent: (color: string | undefined) => void;
  readonly confirm: (signal: AbortSignal) => Promise<boolean>;
}

//
// Controller.
//

// The desktop gives us its copy under an opaque name. Compare only files the size
// of a shipped picture. A person's own photo can be much larger than all five.
async function copiedWallpaper(directory: string, picture: string): Promise<SetupWallpaper | undefined> {
  const file = await open(picture, "r");
  try {
    const { size } = await file.stat();
    for (const name of SETUP_WALLPAPERS) {
      const path = directory + "/" + name + ".webp";
      if ((await stat(path).catch(() => undefined))?.size !== size) continue;
      const original = await readFile(path);
      const copy = Buffer.alloc(original.length + 1);
      const { bytesRead } = await file.read(copy, 0, copy.length, 0);
      if (bytesRead === original.length && original.equals(copy.subarray(0, bytesRead))) return name;
    }
    return undefined;
  } finally {
    await file.close();
  }
}

// The settings file watcher and the write reply can arrive in either order.
async function save<T, W>(
  source: WritableSource<T, W>, before: SystemValue<T>, edit: W, matches: (value: T) => boolean,
): Promise<Failure | undefined> {
  if (before.kind !== "value" || current(source) !== before) return "unknown";
  if (matches(before.value)) return undefined;
  const result = await write(source, edit);
  if (result.kind !== "done") {
    return result.kind === "refused" || result.kind === "unavailable" ? result.kind : "unknown";
  }
  if (current(source) === before) {
    await new Promise<void>(resolve => {
      const stop = watch(source, end);
      const timeout = setTimeout(end, 2000);
      function end() {
        clearTimeout(timeout);
        stop();
        resolve();
      }
    });
  }
  const after = current(source);
  return after.kind === "value" && matches(after.value) ? undefined : "unknown";
}

export const useSetupAppearance = controller(function useSetupAppearance(
  directory: string,
): SetupAppearanceController {
  const look = useSystemValue(appearance.settings);
  const background = useSystemValue(wallpaper.settings);
  const settings = look.kind === "value" ? look.value : undefined;
  const selected = background.kind === "value" ? background.value : undefined;
  const [isSaving, setSaving] = useState(false);
  const [failure, setFailure] = useState<Failure>();
  const [failedChoices, setFailedChoices] = useState<{ choice: Choice; reason: Failure }[]>([]);
  const pending = useRef<symbol | undefined>(undefined);
  const active = useRef<SetupAppearanceController["confirm"] | undefined>(undefined);
  const isAvailable = !!settings && !!selected && (selected.choice !== "picture" || !!selected.picture);
  const canConfirm = isAvailable && !isSaving && !failedChoices.length;
  const needsMatch = settings?.accentFollowsWallpaper === undefined && settings?.accentColor === undefined;
  const path = (name: SetupWallpaper) => directory + "/" + name + ".webp";
  const needsPicture = !selected?.choice && !selected?.picture;
  const picture = needsPicture ? path("Sunset") : selected?.picture;
  const name = SETUP_WALLPAPERS.find(item => path(item) === picture);
  const [copy, setCopy] = useState<{ directory: string; picture: string; name: SetupWallpaper | undefined }>();
  const restored = copy?.picture === picture && copy?.directory === directory ? copy.name ?? "current" : undefined;

  useEffect(() => {
    if (name || !picture) return;
    let active = true;
    void copiedWallpaper(directory, picture).catch(() => undefined).then(found => {
      if (active) setCopy({ directory, picture, name: found });
    });
    return () => { active = false; };
  }, [directory, name, picture]);

  useLayoutEffect(() => {
    setFailedChoices([]);
    setFailure(undefined);
    setSaving(false);
    return () => {
      pending.current = undefined;
    };
  }, [directory]);

  const submit = async (
    choice: Choice | undefined, operation: (isLive: () => boolean) => Promise<Failure | undefined>,
  ) => {
    if (!mayConfirm() || active.current !== confirm || pending.current || isSaving || !isAvailable
      || current(appearance.settings) !== look || current(wallpaper.settings) !== background) return false;
    const id = Symbol();
    pending.current = id;
    setSaving(true);
    const isLive = () => pending.current === id;
    const reason = await operation(isLive).catch(() => "unknown" as const);
    if (!isLive()) return false;
    pending.current = undefined;
    setSaving(false);
    setFailure(reason);
    if (choice) {
      const others = failedChoices.filter(item => item.choice !== choice);
      setFailedChoices(reason ? [{ choice, reason }, ...others] : others);
    }
    return !reason;
  };

  const savePicture = async (name: SetupWallpaper) => {
    const failure = await save(
      wallpaper.settings, background, { picture: path(name) },
      value => value.choice === "picture" && !!value.picture &&
        (value.picture === path(name) || value.picture !== selected?.picture),
    );
    if (failure) return failure;
    const kept = current(wallpaper.settings);
    if (kept.kind !== "value" || !kept.value.picture) return "unknown";
    if (kept.value.picture === path(name)) return undefined;
    const found = await copiedWallpaper(directory, kept.value.picture);
    return found === name && current(wallpaper.settings) === kept ? undefined : "unknown" as const;
  };
  const saveAccent = (color: string | undefined) => color === undefined
    ? save(appearance.settings, look, { accentFollowsWallpaper: true }, value => value.accentFollowsWallpaper === true)
    : save(appearance.settings, look, { accentColor: color },
      value => value.accentFollowsWallpaper === false && value.accentColor === color);

  const confirm = async (signal: AbortSignal) => {
    if (!canConfirm || signal.aborted) return false;
    return submit(undefined, async isLive => {
      if (needsPicture) {
        const failed = await savePicture("Sunset");
        if (failed) return failed;
      }
      if (!isLive() || signal.aborted) return "unknown";
      const kept = current(wallpaper.settings);
      if (kept.kind !== "value" || (!needsPicture && kept !== background)) return "unknown";
      if (needsMatch) {
        const failed = await saveAccent(undefined);
        if (failed) return failed;
      }
      const now = current(appearance.settings);
      if (signal.aborted || current(wallpaper.settings) !== kept || now.kind !== "value"
        || now.value.colorScheme !== settings?.colorScheme
        || now.value.accentFollowsWallpaper !== (needsMatch ? true : settings?.accentFollowsWallpaper)
        || (!now.value.accentFollowsWallpaper && now.value.accentColor !== settings?.accentColor)) return "unknown";
      return undefined;
    });
  };

  useLayoutEffect(() => {
    active.current = confirm;
    return () => {
      active.current = undefined;
    };
  });

  return {
    theme: settings?.colorScheme ?? "automatic",
    wallpaper: selected?.choice === "gradient" ? "gradient" : name ?? restored,
    picture,
    accent: settings?.accentColor,
    isMatching: settings?.accentFollowsWallpaper ?? needsMatch,
    isAvailable,
    isSaving,
    failure: look.kind === "noService" || background.kind === "noService" ? "unavailable"
      : failure ?? failedChoices[0]?.reason,
    failedChoice: failedChoices[0]?.choice,
    canConfirm,
    onTheme: theme => {
      const colorScheme = theme === "automatic" ? undefined : theme;
      void submit("theme", () => save(appearance.settings, look, { colorScheme }, value => value.colorScheme === colorScheme));
    },
    onWallpaper: name => { void submit("wallpaper", () => savePicture(name)); },
    onAccent: color => { void submit("accent", () => saveAccent(color)); },
    confirm,
  };
});
