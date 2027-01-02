import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  current, useSystemValue, useSystemWrite, type SystemRefusal, type SystemValue, type wallpaper, type WallpaperSettings,
} from "@rouge-kit/system";

//
// Types.
//

/** The pictures that come with the system, which first-start setup offers too. */
export const SHIPPED = ["Sunset", "Glacier", "Spectrum", "Fog", "Night"] as const;
export type Shipped = (typeof SHIPPED)[number];
export type WallpaperChoice = Shipped | "gradient";

export interface Offered {
  readonly name: Shipped;
  readonly path: string;
}

export interface WallpaperController {
  readonly value: SystemValue<WallpaperSettings>;
  /** The shipped pictures that are on this computer. Undefined while they are looked for. */
  readonly offered: readonly Offered[] | undefined;
  /** Which of the choices is in force. None: a picture of another kind, or not known. */
  readonly chosen: WallpaperChoice | undefined;
  readonly refusal: SystemRefusal | undefined;
  readonly onChoose: ((choice: WallpaperChoice) => void) | undefined;
}

//
// Functions.
//

const pathOf = (folder: string, name: Shipped) => join(folder, `${name}.webp`);

// The desktop keeps its copy under a name of its own, so the copy is known by what is in it. Only a
// file of the same size is read: a person's own photo can be far larger.
async function originalOf(offered: readonly Offered[], picture: string): Promise<Shipped | undefined> {
  const { size } = await stat(picture);
  for (const { name, path } of offered) {
    if ((await stat(path)).size === size && (await readFile(path)).equals(await readFile(picture))) {
      return name;
    }
  }
  return undefined;
}

//
// Controller.
//

export const useWallpaper = controller(function useWallpaper(
  source: typeof wallpaper.settings, folder: string,
): WallpaperController {
  const value = useSystemValue(source);
  const { set, refusal } = useSystemWrite(source);
  const [offered, setOffered] = useState<readonly Offered[]>();
  const picture = value.kind === "value" ? value.value.picture : undefined;
  const [copy, setCopy] = useState<{ picture: string; name: Shipped | undefined }>();

  useEffect(() => {
    let isHere = true;
    void Promise.all(SHIPPED.map(name => {
      const path = pathOf(folder, name);
      return stat(path).then(() => ({ name, path }), () => undefined);
    })).then(found => {
      if (isHere) {
        setOffered(found.filter(one => one !== undefined));
      }
    });
    return () => {
      isHere = false;
    };
  }, [folder]);

  const named = offered?.find(one => one.path === picture)?.name;
  useEffect(() => {
    if (!offered || !picture || named) {
      return undefined;
    }
    let isHere = true;
    void originalOf(offered, picture).catch(() => undefined).then(name => {
      if (isHere) {
        setCopy({ picture, name });
      }
    });
    return () => {
      isHere = false;
    };
  }, [offered, picture, named]);

  const chosen: WallpaperChoice | undefined = value.kind !== "value" ? undefined
    : picture !== undefined ? named ?? (copy?.picture === picture ? copy.name : undefined)
    : value.value.choice === "picture" ? undefined : "gradient";

  return {
    value, offered, chosen, refusal,
    onChoose: value.kind !== "value" ? undefined : choice => {
      if (current(source).kind === "value" && choice !== chosen) {
        set({ picture: choice === "gradient" ? undefined : pathOf(folder, choice) });
      }
    },
  };
});
