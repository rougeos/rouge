import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import {
  appsForKind, openableKinds, readSettingsLink, saveDefaultApp, type KindResult, type KindsResult, type SaveResult,
} from "@rouge-kit/apps";
import { languageTag, t, useLocale } from "@rouge-kit/intl";
import { controller, onLaunch } from "@rouge-kit/react";
import { prepareDefaultAppsSearch } from "./defaultAppsSearch.ts";

//
// Types.
//

type List = KindsResult | { readonly kind: "loading" } | { readonly kind: "failed" };
type Answer = KindResult | { readonly kind: "failed" };

interface Save {
  readonly fileKind: string;
  readonly appId: string;
  readonly result: SaveResult | { readonly kind: "saving" } | { readonly kind: "unknown" };
}

export interface DefaultAppsController {
  readonly list: List;
  readonly detail: Answer | { readonly kind: "page" } | { readonly kind: "loading" } | undefined;
  /** Only the current visit's choice. The list remains authoritative for the actual default. */
  readonly saveState: Save | undefined;
  /** Why writes are blocked across kinds, even when this visit has no result. */
  readonly saveBlocked: "saving" | "choicesUnreadable" | undefined;
  /** Only a press on an offered app may call this. */
  readonly save: ((appId: string) => void) | undefined;
  readonly refresh: () => void;
  /** Leaving the page clears the selection and retires any lookup. */
  readonly select: (fileKind: string | undefined) => void;
}

type Selection =
  | { readonly kind: "page" }
  | { readonly kind: "manual"; readonly fileKind: string }
  | { readonly kind: "invited"; readonly fileKind: string; readonly detail?: { readonly snapshot: symbol; readonly answer: Answer } };

//
// Controller.
//

export const useDefaultApps = controller(function useDefaultApps(query: string): DefaultAppsController {
  const { language } = useLocale();
  const [list, setList] = useState<List>({ kind: "loading" });
  const pending = useRef<Promise<KindsResult> | undefined>(undefined);
  const [selection, setSelection] = useState<Selection>();

  const [saveState, setSaveState] = useState<Save>();
  const [blocked, setBlocked] = useState<DefaultAppsController["saveBlocked"]>();
  const currentSave = useRef<DefaultAppsController["save"]>(undefined);

  const choose = (next: Selection | undefined) => {
    currentSave.current = undefined;
    setSaveState(undefined);
    setSelection(next);
  };

  // Share an in-flight read across repeated effects and refresh presses.
  useEffect(() => {
    if (list.kind !== "loading") return;
    const read = pending.current ??= openableKinds();
    let active = true;
    const settle = (result: List) => {
      if (!active || pending.current !== read) return;
      pending.current = undefined;
      if (result.kind === "kinds" && result.kinds.some(row => row.reason === "choicesUnreadable")) {
        setBlocked(current => current ?? "choicesUnreadable");
      }
      setList(result);
    };
    void read.then(settle, () => settle({ kind: "failed" }));
    return () => { active = false; };
  }, [list]);

  // A failed list says nothing about which types have handlers. Keep the
  // invitation while waiting for a fresh list, without showing old choices.
  const search = useMemo(() => list.kind === "kinds"
    ? prepareDefaultAppsSearch(list.kinds, languageTag(language), group => group === "web" ? t.string`Browser` : t.string`Mail`)
    : undefined, [list, language]);
  const snapshot = useMemo(() => Symbol(), [list]);
  const { rows, selected } = search?.(query, selection && selection.kind !== "page" ? selection.fileKind : undefined) ?? {};
  const invitation = selection?.kind === "invited" ? selection : undefined;
  const answer = invitation?.detail?.snapshot === snapshot ? invitation.detail.answer : undefined;
  const request = search && !selected && !answer ? invitation : undefined;

  useEffect(() => onLaunch(launch => {
    if (launch.kind !== "link") return;
    const page = readSettingsLink(launch.uri);
    if (page?.page !== "apps.defaults") return;
    choose(page.kind ? { kind: "invited", fileKind: page.kind } : { kind: "page" });
  }), []);

  // An invited type with no installed viewer may have no row in the list.
  useEffect(() => {
    if (!request) return;
    let active = true;
    const read = async () => {
      let result: Answer;
      try {
        result = await appsForKind(request.fileKind);
      } catch {
        result = { kind: "failed" };
      }
      if (!active) return;
      if (result.kind === "apps" && result.reason === "choicesUnreadable") {
        setBlocked(current => current ?? "choicesUnreadable");
      }
      // An alias can reveal a change to a row already in the unfiltered
      // list. Recheck the whole list once, keeping the canonical invitation.
      const fileKind = result.kind === "apps" ? result.fileKind : request.fileKind;
      const row = list.kind === "kinds" && fileKind !== request.fileKind
        ? list.kinds.find(item => item.fileKind === fileKind) : undefined;
      if (row && result.kind === "apps") {
        const names = new Map(result.apps.map(app => [app.id, app.name]));
        if (row.defaultId !== result.defaultId || row.defaultFrom !== result.defaultFrom || row.reason !== result.reason
          || row.apps.length !== names.size || row.apps.some(app => names.get(app.id) !== app.name)) {
          setList(current => current === list ? { kind: "loading" } : current);
        }
      }
      setSelection(current => current === request
        ? { kind: "invited", fileKind, detail: { snapshot, answer: result } }
        : current);
    };
    void read();
    return () => { active = false; };
  }, [request, snapshot, list]);

  const detail = selected ? { ...selected, kind: "apps" as const }
    : request ? { kind: "loading" as const }
    : selection?.kind === "page" ? selection : answer;

  // A press can outlive its selection, list or window. Retire it synchronously
  // on a change or submission, even before the next commit.
  const save = (appId: string) => {
    if (currentSave.current !== save || detail?.kind !== "apps" || !detail.apps.some(app => app.id === appId)) return;
    currentSave.current = undefined;
    const choice: Save = { fileKind: detail.fileKind, appId, result: { kind: "saving" } };
    setBlocked("saving");
    setSaveState(choice);
    const finish = (result: Save["result"]) => {
      setSaveState(current => current === choice ? { ...choice, result } : current);
      // The writer can find damage in an unrelated choice even when the
      // reader still shows defaults. Changing rows cannot repair that list.
      setBlocked(result.kind === "choicesUnreadable" ? result.kind : undefined);
      // Even a failed browser write can have changed one scheme. A read
      // that began before the writer finished cannot confirm the outcome.
      pending.current = undefined;
      setList({ kind: "loading" });
    };
    void saveDefaultApp(detail.fileKind, appId).then(finish, () => finish({ kind: "unknown" }));
  };
  const action = !blocked && search && detail?.kind === "apps" && detail.apps.length ? save : undefined;
  useLayoutEffect(() => {
    currentSave.current = action;
    return () => { currentSave.current = undefined; };
  }, [action]);

  return {
    list: list.kind === "kinds" ? { kind: "kinds", kinds: rows ?? [] } : list,
    detail: search ? detail : undefined,
    saveState,
    saveBlocked: blocked,
    save: action,
    refresh: () => {
      currentSave.current = undefined;
      setBlocked(current => current === "saving" ? current : undefined);
      setSaveState(current => current?.result.kind === "choicesUnreadable" ? undefined : current);
      setList(current => current.kind === "loading" ? current : { kind: "loading" });
    },
    select: (fileKind: string | undefined) => choose(fileKind === undefined ? undefined : { kind: "manual", fileKind }),
  };
});
