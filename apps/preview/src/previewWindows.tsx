import type { FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { EmptyState, WindowFrame } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { Window } from "@rouge-kit/react";
import { PREVIEW_WINDOW_KEYMAP, PREVIEW_WINDOW_MENUS } from "./commands.ts";
import { Preview } from "./preview.tsx";
import { useDocumentWindows } from "./useDocumentWindows.ts";

//
// Constants.
//

// The first decode target, until a window has a layout.
const FIRST_SIZE = { width: 864, height: 540 };

// The app ends with this window.
const onCloseEmpty = () => {};

//
// Component.
//

export const PreviewWindows: FC = () => {
  const { documents, isEmptyShown, onCloseDocument } = useDocumentWindows();
  const registry = useCommandRegistry(PREVIEW_WINDOW_KEYMAP, PREVIEW_WINDOW_MENUS);

  return (
    <>
      {documents.map(document => (
        <Preview
          key={document.id}
          windowId={document.id}
          path={document.path}
          contentSize={FIRST_SIZE}
          testID="viewer"
          onClose={() => onCloseDocument(document.id)}
        />
      ))}
      {isEmptyShown && (
        <Window key="empty" isRestorable={false} onClose={onCloseEmpty}>
          <CommandWindow registry={registry}>
            <WindowFrame title={t`Preview`} isAppWindow testID="preview-empty">
              <EmptyState title={t`No Document Open`} description={t`Open a picture or a PDF from Files.`} />
            </WindowFrame>
          </CommandWindow>
        </Window>
      )}
    </>
  );
};
