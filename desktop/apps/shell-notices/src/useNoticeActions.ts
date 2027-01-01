// What a person does with a notice, the same in a banner and in the column.
import { useCallback } from "react";
import { BUILT_SETTINGS_PAGES, openSettings, startApp } from "@rouge-kit/apps";
import { log } from "@rouge-kit/react";
import type { NoticeView } from "./noticeView.ts";
import { settingsPageOf } from "./rules.ts";
import { startNotices } from "./start.ts";

//
// Types.
//

export interface NoticeActions {
  /** A press on the notice, or on Open Again. The notice is gone once its app has started, and
   *  stays where it could not. One of little disk space opens Storage in Settings, and is gone once
   *  Settings has the request. On the offer of the apps that were open: Open. */
  readonly open: (notice: NoticeView) => void;
  readonly clear: (ids: readonly number[]) => void;
}

//
// Hook.
//

export const useNoticeActions = (): NoticeActions => {
  const clear = useCallback((ids: readonly number[]) => {
    void startNotices().then(notices => notices.clear(ids));
  }, []);
  const open = useCallback(
    (notice: NoticeView) => {
      if (notice.kind === "appsLeft") {
        void startNotices().then(notices => notices.openOffer(notice.id));
        return;
      }
      const page = settingsPageOf(notice.kind, BUILT_SETTINGS_PAGES);
      if (page) {
        // First thing in the press, so that Settings may come forward.
        openSettings({ page }).then(
          ({ kind }) => {
            if (kind === "delivered") {
              clear([notice.id]);
            } else {
              log(`[notices] Settings did not say that it has the request for ${page}`);
            }
          },
          (error: unknown) => log(`[notices] Settings could not be asked to open ${page}: ${(error as Error).name}`),
        );
        return;
      }
      startApp(notice.app).then(
        result => {
          if (result.kind === "activated" || result.kind === "started") {
            clear([notice.id]);
          } else {
            // The kind of answer alone: it says nothing of what the notice says.
            log(`[notices] an app was not started: ${result.kind}`);
          }
        },
        // No app's id in the log: what a notice says is private.
        (error: unknown) => log(`[notices] an app could not be asked to start: ${(error as Error).name}`),
      );
    },
    [clear],
  );
  return { open, clear };
};
