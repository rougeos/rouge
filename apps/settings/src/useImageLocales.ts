// The locales the image has, read from its folder of them: no service lists them.
import { access, readdir } from "node:fs/promises";
import { join } from "node:path";
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { utf8Locales } from "./locales.ts";

export interface ImageLocalesController {
  readonly status: "reading" | "unreadable" | "listed";
  readonly locales: readonly string[];
}

const NONE: ImageLocalesController = { status: "reading", locales: [] };

// A folder without its LC_CTYPE is no locale, as the accounts service reads them.
async function read(folder: string): Promise<ImageLocalesController> {
  try {
    const names = await Promise.all((await readdir(folder)).map(name =>
      access(join(folder, name, "LC_CTYPE")).then(() => name, () => undefined)));
    const locales = utf8Locales(names.filter(name => name !== undefined));
    return locales.length > 0 ? { status: "listed", locales } : { status: "unreadable", locales };
  } catch {
    return { status: "unreadable", locales: [] };
  }
}

export const useImageLocales = controller(function useImageLocales(folder: string): ImageLocalesController {
  const [found, setFound] = useState(NONE);
  useEffect(() => {
    let isLeft = false;
    void read(folder).then(next => {
      if (!isLeft) {
        setFound(next);
      }
    });
    return () => {
      isLeft = true;
    };
  }, [folder]);
  return found;
});
