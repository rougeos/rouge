import {useCallback, useSyncExternalStore} from "react";

export type Appearance = "system" | "light" | "dark";

export const APPEARANCE_OPTIONS: readonly Appearance[] = [
  "system",
  "light",
  "dark",
];

export const APPEARANCE_STORAGE_KEY = "site-appearance";

const APPEARANCE_EVENT = "site-appearance-change";

// Runs synchronously inside <head> before first paint to prevent a theme flash
// when the user previously chose an explicit light or dark appearance.
export const APPEARANCE_INIT_SCRIPT = `(function(){try{var a=localStorage.getItem(${JSON.stringify(APPEARANCE_STORAGE_KEY)});if(a==='light'||a==='dark'){document.documentElement.setAttribute('data-appearance',a);}}catch(e){}})();`;

function isAppearance(value: string | null): value is Appearance {
  return value === "system" || value === "light" || value === "dark";
}

export function readStoredAppearance(): Appearance {
  if (typeof window === "undefined") {
    return "system";
  }
  try {
    const stored = window.localStorage.getItem(APPEARANCE_STORAGE_KEY);
    if (isAppearance(stored)) {
      return stored;
    }
  } catch {
    // Ignore storage access errors in restricted browsing contexts.
  }
  return "system";
}

export function applyAppearance(appearance: Appearance): void {
  if (typeof document !== "undefined") {
    if (appearance === "system") {
      document.documentElement.removeAttribute("data-appearance");
    } else {
      document.documentElement.setAttribute("data-appearance", appearance);
    }
  }

  if (typeof window !== "undefined") {
    try {
      if (appearance === "system") {
        window.localStorage.removeItem(APPEARANCE_STORAGE_KEY);
      } else {
        window.localStorage.setItem(APPEARANCE_STORAGE_KEY, appearance);
      }
    } catch {
      // Ignore storage access errors in restricted browsing contexts.
    }
    window.dispatchEvent(new Event(APPEARANCE_EVENT));
  }
}

function subscribeAppearance(onStoreChange: () => void): () => void {
  if (typeof window === "undefined") {
    return () => {};
  }

  const handleStorage = (event: StorageEvent): void => {
    if (event.key !== null && event.key !== APPEARANCE_STORAGE_KEY) {
      return;
    }
    const next = readStoredAppearance();
    if (next === "system") {
      document.documentElement.removeAttribute("data-appearance");
    } else {
      document.documentElement.setAttribute("data-appearance", next);
    }
    onStoreChange();
  };

  window.addEventListener(APPEARANCE_EVENT, onStoreChange);
  window.addEventListener("storage", handleStorage);
  return () => {
    window.removeEventListener(APPEARANCE_EVENT, onStoreChange);
    window.removeEventListener("storage", handleStorage);
  };
}

function getServerAppearance(): Appearance {
  return "system";
}

export function useAppearance(): readonly [
  Appearance,
  (next: Appearance) => void,
] {
  const appearance = useSyncExternalStore(
    subscribeAppearance,
    readStoredAppearance,
    getServerAppearance
  );

  const setAppearance = useCallback((next: Appearance) => {
    applyAppearance(next);
  }, []);

  return [appearance, setAppearance] as const;
}
