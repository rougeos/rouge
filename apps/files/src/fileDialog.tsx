import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { CommandScope, CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import {
  Button, Column, Dialog, QuickLook, Row, Select, Sidebar, WindowContent, WindowFrame, useMetrics, type SidebarSection,
} from "@rouge-kit/components";
import { download, fileText, folderCode, house } from "@rouge-kit/icons";
import { plural, t, Tr, type Text } from "@rouge-kit/intl";
import { native, type HostNode, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { destinationName, isTextName } from "./byteNames.ts";
import { FILES_KEYMAP, FILES_MENUS } from "./commands.ts";
import type { DialogState } from "./dialogRequest.ts";
import { DialogTable } from "./dialogTable.tsx";
import { FilesToolbar } from "./filesToolbar.tsx";
import { folderIndex } from "./folderRows.ts";
import { invalidName } from "./rename.ts";
import { SaveActions } from "./saveActions.tsx";
import { useFileDialog, type FilePreview } from "./useFileDialog.ts";
import { useStandardFolders } from "./useStandardFolders.ts";

//
// Constants.
//

const PLACE_ICONS = { documents: fileText, downloads: download, projects: folderCode };

// Keep each name's spelling and direction separate from its neighbours.
// Labels are never parsed back into paths or used as the Select values.
const displayPath = (path: string) => path.split("/").map(key => `\u2068${destinationName(key)}\u2069`).join(" / ");

//
// Props.
//

export interface FileDialogProps {
  readonly title: Text;
  readonly isAppWindow?: boolean;
  readonly isInitiallyBrowsing?: boolean;
  readonly testID: string;
  readonly onSimpleSizeChange?: (size: WindowSize | undefined) => void;
}

//
// Style.
//

const Browser = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Content = tiwi(Column)`
  min-w-0
  min-h-0
  flex-1
`;

const Body = tiwi(Row)`
  min-w-0
  flex-1
  min-h-0
`;

const Actions = tiwi(Row)`
  items-center
  gap-2
  pe-3
  pt-1
  pb-3
  shrink-0
`;

const Hint = tiwi.text`
  text-xs
  text-secondary
  truncate
  flex-1
  min-w-0
`;

const Notice = tiwi.text`
  text-xs
  text-danger
  whitespace-normal
  pe-3
  pb-1
`;

const SidePane = tiwi(Column)`
  w-[164px]
  shrink-0
  h-full
  pt-1
`;

const Options = tiwi(Row)`
  shrink-0
  gap-2
  items-center
  pe-3
  pb-2
  ${{
    simple: "px-5",
  }}
`;

const Destination = tiwi.scroll`
  min-w-0
  flex-1
  h-10
  scroll-fade
  focus-visible:ring-2
  ring-focus-ring
  ring-inset
`;

const Path = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  shrink-0
`;

const Confirm = tiwi.view`
  max-w-[184px]
`;

//
// Component.
//

export const FileDialog: FC<FileDialogProps> = props => {
  const { title, isAppWindow, isInitiallyBrowsing, testID, onSimpleSizeChange } = props;
  const registry = useCommandRegistry(FILES_KEYMAP, isAppWindow ? FILES_MENUS : undefined);
  const [preview, setPreview] = useState<FilePreview>();
  const [areThumbnailsShown, setAreThumbnailsShown] = useState(false);
  const view = useFileDialog(preview);
  const { state, links, navigation, check, acceptLabel, cancel, mayConfirm } = view;
  const { path, selected, name, snapshot, filters, filter, isMatching } = state;
  const { go, step, parent, canGoBack, canGoForward, hasParent, search, setSearch } = navigation;
  const [isSimple, setSimple] = useState(name !== undefined && !isInitiallyBrowsing);
  const [refusal, setRefusal] = useState<{ name: string; reason: Text }>();
  const nameField = useRef<HostNode>(null);
  const [replacement, setReplacement] = useState<DialogState>();
  const isReplacing = replacement === state;

  // A conflict belongs to the listing that rejected the name.
  useLayoutEffect(() => {
    setRefusal(undefined);
  }, [path, snapshot]);

  useLayoutEffect(() => {
    if (check?.kind === "nameRefused") {
      void native.focusFirst(nameField);
    }
  }, [check]);

  const { destinations } = useStandardFolders();
  const { folder, places, sections, fullPath, needsPath } = useMemo(() => {
    const home = t.string`Home`;
    const placeNames = destinations.map(({ kind, path }) => ({
      kind, path, label: kind === "documents" ? t.string`Documents` : kind === "downloads" ? t.string`Downloads` : t.string`Projects`,
    }));
    const short = (key: string) => {
      const role = placeNames.find(place => place.path === key);
      return role?.label ?? displayPath(key.split("/").slice(-2).join("/"));
    };
    const label = path ? short(path) : home;
    const destination = displayPath(path);
    const collides = (value: string) => displayPath(home) === value
      || placeNames.some(place => place.path !== path && displayPath(place.label) === value);
    const folder = path && collides(label) ? t`${home} / ${destination}` : label;
    const places = placeNames.map(place => {
      if (place.path === path || displayPath(place.label) !== label) {
        return place;
      }
      const location = displayPath(place.path);
      return { ...place, label: t`${place.label} (${location})` };
    });
    const sections: SidebarSection[] = [{
      id: "favorites", title: t`Favorites`, items: [
        { id: "/", label: home, icon: house },
        ...places.map(place => ({ id: place.path, label: place.label, icon: PLACE_ICONS[place.kind] })),
      ],
    }];
    const fullPath = path ? t`${home} / ${destination}` : home;
    const needsPath = !!path && (path.includes("/") || path.length > 16 || (label !== path && label !== displayPath(path)));
    return { folder, places, sections, fullPath, needsPath };
  }, [destinations, path]);

  const selectedCount = selected.length;
  const fileName = name && isTextName(name) ? displayPath(name) : "";
  const isFolder = selected.length === 1 && links.isOpenable(selected[0]);
  const canOpen = selectedCount === 1 && !links.isDisabled(selected[0])
    && (isFolder || (name !== undefined ? isTextName(selected[0]) : links.openChoice?.kind === "eligible"));
  const isChecking = check?.kind === "checking";
  const { openChoice, reviewDestination } = links;
  const status = isChecking ? t`Checking…`
    : check?.kind === "changed" ? t`The selection changed. Check it again.`
    : check?.kind === "notAllowed" ? t`Choose a different file.`
    : check?.kind === "folderUnavailable" || snapshot?.error ? t`Can’t open this folder`
    : check?.kind === "noAnswer" ? t`The disk didn’t respond. Try again.`
    : check?.kind === "noRoom" ? t`Not enough space. Try another disk.`
    : check?.kind === "roomUnknown" ? t`Can’t check free space. Try again.`
    : reviewDestination ? t`Check the destination again.`
    : openChoice?.kind === "tooMany" ? t`Choose at most ${openChoice.limit} files.`
    : openChoice?.kind === "reselect" ? t`Select the files again.`
    : undefined;
  const canConfirm = !!snapshot && !snapshot.error && !isChecking && !isMatching
    && (isFolder || (name !== undefined ? !selected.some(links.isDisabled) : openChoice?.kind === "eligible"));

  const canQuickLook = !!snapshot && !isChecking && !isMatching && !isReplacing && !isSimple && selectedCount > 0
    && selected.every(key => !links.isDisabled(key) && folderIndex(snapshot).get(key)?.kind === "file");
  const item = canQuickLook ? view.item : undefined;
  const dismiss = () => setPreview(undefined);
  useLayoutEffect(() => {
    // A lost target must not bring the panel back on a later selection.
    if (preview && !item) {
      dismiss();
    } else if (preview?.name !== undefined && selectedCount === 1) {
      setPreview({ snapshot: preview.snapshot });
    }
  }, [preview, item, selectedCount]);
  const togglePreview = () => {
    if (item) {
      dismiss();
    } else if (canQuickLook) {
      setPreview({ snapshot, name: selectedCount > 1 ? selected[0] : undefined });
    }
  };
  const stepPreview = (by: -1 | 1) => {
    if (!item || !preview) {
      return;
    }
    const group = preview.name === undefined ? undefined : new Set(selected);
    const files = view.rows.filter(row => row.kind === "file" && (!group || group.has(row.name))
      && (name === undefined || isTextName(row.name)));
    const next = files[files.findIndex(row => row.name === (preview.name ?? selected[0])) + by];
    if (next) {
      if (group) {
        setPreview({ snapshot: preview.snapshot, name: next.name });
      } else {
        links.select([next.name]);
      }
    }
  };

  const showPath = view.hasDestinationHint && needsPath;
  const hasOptions = showPath || filters.length > 0;
  const controlHeight = useMetrics("large").height;
  // A 38 pt title and 5 pt inset leave the same 16 pt gap as the rows.
  const simpleHeight = isReplacing ? 288 : 38 + 5 + 3 * controlHeight + 48 + (status ? 22 : 0)
    + (showPath ? 48 : hasOptions ? controlHeight + 8 : 0);
  useLayoutEffect(() => {
    onSimpleSizeChange?.(isSimple ? { width: 440, height: simpleHeight } : undefined);
  }, [isSimple, simpleHeight, onSimpleSizeChange]);

  const changeName = (value: string) => {
    setRefusal(undefined);
    view.changeName(value);
  };
  const confirm = async (replace?: "replace", submittedName = name) => {
    if (!mayConfirm() || !canConfirm || isReplacing !== !!replace) {
      return;
    }
    dismiss();
    if (!isFolder && submittedName !== undefined) {
      // Return can carry the last edit before it renders. Explain that
      // spelling, but only confirm the name the request has observed.
      const existing = snapshot && folderIndex(snapshot).get(submittedName);
      const reason = invalidName(submittedName)
        ?? (existing && existing.kind !== "file" ? t`Choose a name that isn’t already in use.` : undefined);
      if (reason) {
        setRefusal({ name: submittedName, reason });
        void native.focusFirst(nameField);
        return;
      }
      if (submittedName !== name) return;
    }
    if (!isFolder && reviewDestination) {
      await reviewDestination();
      return;
    }
    if (replace) {
      setReplacement(undefined);
    }
    if (await links.confirm(replace) === "askReplace") {
      setReplacement(state);
    }
  };
  const open = (keys: readonly string[]) => {
    if (!mayConfirm() || isReplacing || keys.length !== 1) {
      return;
    }
    dismiss();
    const [key] = keys;
    if (links.isOpenable(key)) {
      links.open(keys);
    } else if (name !== undefined) {
      if (isTextName(key) && snapshot && folderIndex(snapshot).get(key)?.kind === "file") {
        changeName(key);
      }
    } else if (selected.length === 1 && selected[0] === key) {
      void confirm();
    }
  };
  const options = hasOptions && (
    <Options role="none" $simple={isSimple}>
      {showPath && (
        <Destination focusable testID={`${testID}-destination`}>
          <Path>{fullPath}</Path>
        </Destination>
      )}
      {filters.length > 0 && (
        <Select
          label={t`File Type`}
          size="large"
          width={160}
          value={filter === undefined ? "all" : String(filter)}
          options={[...filters.map((item, index) => ({ value: String(index), label: item.name })), { value: "all", label: t`All Files` }]}
          testID={`${testID}-filter`}
          onChange={value => view.changeFilter(value === "all" ? undefined : Number(value))}
        />
      )}
    </Options>
  );
  const save = name !== undefined && (
    <SaveActions
      isSimple={isSimple}
      path={path}
      folder={folder}
      places={places}
      status={status}
      name={name}
      nameField={nameField}
      error={check?.kind === "nameRefused" ? t`Choose a name Windows can use on this disk.`
        : refusal?.name === name ? refusal.reason : undefined}
      isLoading={!snapshot}
      isQuickLookOpen={!!item}
      canSave={canConfirm && !isReplacing}
      action={isFolder ? t`Open Folder` : reviewDestination ? t`Review` : acceptLabel || t`Save`}
      testID={testID}
      onFocusName={() => { dismiss(); links.focusName(); }}
      onChange={value => { dismiss(); changeName(value); }}
      onVisit={go}
      onToggle={() => setSimple(false)}
      onSave={value => void confirm(undefined, value)}
      onCancel={cancel}
    />
  );

  return (
    <CommandWindow registry={registry}>
      <WindowFrame
        title={title}
        isAppWindow={isAppWindow}
        onClose={cancel}
        width={isSimple ? 440 : 980}
        height={isSimple ? simpleHeight : 600}
        toolbar={isSimple ? undefined :
          <FilesToolbar
            title={folder}
            search={search}
            canGoBack={canGoBack}
            canGoForward={canGoForward}
            hasParent={hasParent}
            canQuickLook={canQuickLook}
            isQuickLookOpen={!!item}
            testID={`${testID}-toolbar`}
            onQuickLook={togglePreview}
            onStep={step}
            onSimplify={name !== undefined ? () => { dismiss(); links.focusName(); setSimple(true); } : undefined}
            onParent={parent}
            onSearch={setSearch}
          />
        }
        layout="unified"
        testID={testID}
      >
        {isSimple ? <>{options}{save}</> : (
          <Browser role="none">
            <SidePane role="none">
              <CommandScope name="sidebar" isFocusScope className="grow">
                <Sidebar
                  label={t`Places`}
                  sections={sections}
                  selected={path || "/"}
                  testID={`${testID}-sidebar`}
                  onSelect={id => go(id === "/" ? "" : id)}
                />
              </CommandScope>
            </SidePane>
            <Content role="none">
              <Body role="none">
                <WindowContent testID={`${testID}-content`}>
                  <CommandScope name="table" isFocusScope className="grow">
                    <DialogTable
                      title={folder}
                      contentKey={navigation.contentKey}
                      rows={view.rows}
                      selected={selected}
                      previewName={item && preview?.name}
                      direction={state.direction}
                      emptyText={!snapshot ? t`Opening folder…` : snapshot.error ? t`Can’t open this folder`
                        : isMatching ? t`Filtering…` : search || filter !== undefined ? t`No matches` : t`This folder is empty`}
                      allowsSeveral={view.allowsSeveral}
                      canOpen={canOpen}
                      testID={`${testID}-table`}
                      isDisabled={row => row.kind === "other" || links.isDisabled(row.name)
                        || (name !== undefined && row.kind === "file" && !isTextName(row.name))}
                      picture={view.picture}
                      onRowsInView={view.onRowsInView}
                      onSelect={links.select}
                      onSelectAll={links.selectAll}
                      onOrder={view.changeOrder}
                      onStepPreview={stepPreview}
                      onOpen={open}
                    />
                  </CommandScope>
                </WindowContent>
                {item && (
                  <QuickLook
                    item={item}
                    areThumbnailsShown={areThumbnailsShown}
                    testID={`${testID}-quick-look`}
                    onStep={stepPreview}
                    onThumbnailsChange={setAreThumbnailsShown}
                    onClose={dismiss}
                  />
                )}
              </Body>
              {options}
              {save}
              {name === undefined && (
                <>
                  {status && <Notice role="alert">{status}</Notice>}
                  <Actions role="none">
                    <Hint>{selected.length > 1 ? t`${plural(selectedCount, { one: "# item selected", other: "# items selected" })}`
                      : selected.length ? destinationName(selected[0]) : t`Choose a file`}</Hint>
                    <Button size="large" isCancel={!item} onPress={cancel} testID={`${testID}-cancel`}><Tr>Cancel</Tr></Button>
                    <Confirm role="none">
                      <Button variant="primary" size="large" isDefault isDisabled={!canConfirm} testID={`${testID}-open`} onPress={() => void confirm()}>
                        {isFolder ? t`Open Folder` : acceptLabel || t`Open`}
                      </Button>
                    </Confirm>
                  </Actions>
                </>
              )}
            </Content>
          </Browser>
        )}
        {isReplacing && name && (
          <CommandScope name="replacement" isModal>
            <Dialog
              title={t`Replace File?`}
              description={t`“${fileName}” already exists in ${fullPath}. Replacing it will erase its current contents.`}
              confirmLabel={t`Replace`}
              isDestructive
              testID={`${testID}-replace`}
              onCancel={() => setReplacement(undefined)}
              onConfirm={() => void confirm("replace")}
            />
          </CommandScope>
        )}
      </WindowFrame>
    </CommandWindow>
  );
};
