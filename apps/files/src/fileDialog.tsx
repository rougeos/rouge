import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { CommandScope, CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import {
  Button, Checkbox, Column, Dialog, QuickLook, Row, SCALE, Select, Sidebar, TITLE_BAR_HEIGHT, WindowContent, WindowFrame, type SidebarSection,
} from "@rouge-kit/components";
import { plural, t, Tr, useLocale, type Text } from "@rouge-kit/intl";
import { native, type HostNode, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { destinationName, isTextName } from "./byteNames.ts";
import { FILES_KEYMAP, FILES_MENUS } from "./commands.ts";
import { isFolderChoice, type DialogState } from "./dialogRequest.ts";
import { DialogTable } from "./dialogTable.tsx";
import { FilesToolbar } from "./filesToolbar.tsx";
import { folderIndex } from "./folderRows.ts";
import { placesOf } from "./places.ts";
import { invalidName } from "./rename.ts";
import { SaveActions } from "./saveActions.tsx";
import { SaveFields } from "./saveFields.tsx";
import { useFileDialog, type FilePreview } from "./useFileDialog.ts";
import { useStandardFolders } from "./useStandardFolders.ts";
import { useSweptSelection } from "./useSweptSelection.ts";

//
// Constants.
//

// The 38 pt title bar leaves 11 pt below its text. The form adds 9 to
// reach 20, with 12 between fields and 20 above and below the buttons.
export function simpleSaveSize(hasFileType: boolean): WindowSize {
  const fields = hasFileType ? 3 : 2;
  const height = TITLE_BAR_HEIGHT.regular + 9 + (fields + 1) * SCALE.sizes.large.height + (fields - 1) * 12 + 40;
  return { width: 440, height };
}

// Keep each name's spelling and direction separate from its neighbours.
// Labels are never parsed back into paths or used as the Select values.
const displayPath = (path: string) => path.split("/").map(key => `\u2068${destinationName(key)}\u2069`).join(" / ");

// The pin indexes the submitted names, not the table. A single empty
// submitted name denotes the current folder. Never guess an unknown index.
function unreadableSelection({ selected, path, picksFolders }: DialogState, items: readonly number[]) {
  const keys = selected.length ? selected : picksFolders && path ? [path.slice(path.lastIndexOf("/") + 1)] : [];
  const refused = new Set(Array.isArray(items) ? items : []);
  const names = keys.filter((_, index) => refused.has(index));
  if (!names.length) {
    return t`Can’t read the selection. Check permissions and try again.`;
  }
  // Keep the alert short even for a thousand selections. Cut between
  // characters or whole escapes so a byte never looks like a literal.
  const [first, second] = names.slice(0, 2).map(key => {
    const name = destinationName(key);
    if (name.length <= 40) {
      return name;
    }
    const parts = [...name.matchAll(/\\(?:\\|x[0-9A-F]{2}|u\{[0-9A-F]+\})|./gu)];
    const start = parts.find(part => part.index >= 14)!.index;
    const end = parts.findLast(part => part.index <= name.length - 10)!.index;
    return `${name.slice(0, start)}…${name.slice(end)}`;
  });
  const more = names.length - 2;
  return !second ? t`Can’t read “${first}”. Check permissions and try again.`
    : !more ? t`Can’t read “${first}” or “${second}”. Check permissions and try again.`
    : t`Can’t read “${first}”, “${second}” or ${plural(more, { one: "# other item", other: "# other items" })}. Check permissions and try again.`;
}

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

const NameCard = tiwi(Column)`
  shrink-0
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

const Access = tiwi(Row)`
  flex-1
  min-w-0
  items-center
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
  ${{
    layout: {
      simple: `
        px-dialog
        pt-controls
      `,
      full: `
        pe-panel
        pb-controls
      `,
    },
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
  const { path, selected, name, access, picksFolders, snapshot, filters, filter, isMatching } = state;
  const { go, step, parent, canGoBack, canGoForward, hasParent, search, setSearch } = navigation;
  // The table is made anew for its Read Only column, and its rows follow the search and the file type.
  const { drawn, isSweeping, change } = useSweptSelection(
    selected, `${navigation.contentKey}/${search}/${filter}/${view.readOnlyFiles?.size ?? 0}`, links.select,
  );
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
  const { language } = useLocale();
  const { folder, places, sections, fullPath, needsPath } = useMemo(() => {
    const root = t.string`Files`;
    const [top, ...placeNames] = placesOf(destinations);
    const short = (key: string) => {
      const role = placeNames.find(place => place.path === key);
      return role?.label ?? displayPath(key.split("/").slice(-2).join("/"));
    };
    const label = path ? short(path) : root;
    const destination = displayPath(path);
    const collides = (value: string) => displayPath(root) === value
      || placeNames.some(place => place.path !== path && displayPath(place.label) === value);
    const folder = path && collides(label) ? t`${root} / ${destination}` : label;
    const places = placeNames.map(place => {
      if (place.path === path || displayPath(place.label) !== label) {
        return place;
      }
      const location = displayPath(place.path);
      return { ...place, label: t`${place.label} (${location})` };
    });
    const sections: SidebarSection[] = [{
      id: "favorites", title: t`Favorites`,
      items: [top, ...places].map(({ path: id, label, icon }) => ({ id, label, icon })),
    }];
    const fullPath = path ? t`${root} / ${destination}` : root;
    const needsPath = !!path && (path.includes("/") || path.length > 16 || (label !== path && label !== displayPath(path)));
    return { folder, places, sections, fullPath, needsPath };
  }, [destinations, path, language]);

  // What is said follows a drag over the rows. What is done waits for its end.
  const selectedCount = drawn.length;
  const hasOnlyReadOnlyFiles = !!access && selected.length > 0 && selected.every(key => view.readOnlyFiles?.has(key));
  const fileName = name && isTextName(name) ? displayPath(name) : "";
  const isFolder = selected.length === 1 && links.isOpenable(selected[0]);
  const opensFolder = isFolder && !isFolderChoice(state);
  const canOpen = !isSweeping && selectedCount === 1 && !links.isDisabled(selected[0])
    && (isFolder || (name !== undefined ? isTextName(selected[0]) : links.openChoice?.kind === "eligible"));
  const isChecking = check?.kind === "checking";
  const { openChoice, reviewDestination } = links;
  const canChooseAccess = openChoice?.kind === "eligible" && !hasOnlyReadOnlyFiles;
  const status = isChecking ? t`Checking…`
    : check?.kind === "changed" ? t`The selection changed. Check it again.`
    : check?.kind === "notAllowed" ? picksFolders ? t`Choose a different folder.` : t`Choose a different file.`
    : check?.kind === "folderUnavailable" || snapshot?.error ? t`Can’t open this folder`
    : check?.kind === "notReadable" && name === undefined ? unreadableSelection(state, check.items)
    : check?.kind === "noAnswer" ? t`The disk didn’t respond. Try again.`
    : check?.kind === "noRoom" ? t`Not enough space. Try another disk.`
    : check?.kind === "roomUnknown" ? t`Can’t check free space. Try again.`
    : reviewDestination ? t`Check the destination again.`
    : openChoice?.kind === "tooMany" ? picksFolders ? t`Choose at most ${openChoice.limit} folders.` : t`Choose at most ${openChoice.limit} files.`
    : openChoice?.kind === "reselect" ? picksFolders ? t`Check the destination again.` : t`Select the files again.`
    : undefined;
  const canConfirm = !isSweeping && !!snapshot && !snapshot.error && !isChecking && !isMatching
    && (opensFolder || (name !== undefined ? !selected.some(links.isDisabled) : openChoice?.kind === "eligible"));

  const canQuickLook = !isSweeping && !!snapshot && !isChecking && !isMatching && !isReplacing && !isSimple && selectedCount > 0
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
  const { width: simpleWidth, height: formHeight } = simpleSaveSize(filters.length > 0);
  const simpleHeight = isReplacing ? 288 : formHeight + (status ? 22 : 0) + (showPath ? 48 : 0);
  useLayoutEffect(() => {
    onSimpleSizeChange?.(isSimple ? { width: simpleWidth, height: simpleHeight } : undefined);
  }, [isSimple, simpleWidth, simpleHeight, onSimpleSizeChange]);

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
    if (await links.confirm(hasOnlyReadOnlyFiles ? "read" : replace) === "askReplace") {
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
  const fileTypes = filters.map((item, index) => ({ value: String(index), label: item.name }));
  const hasAllFiles = filters.some(item => item.patterns.includes("*"));
  const fileType = filters.length > 0 && (
    <Select
      label={t`File Type`}
      size="large"
      width={name === undefined ? 160 : undefined}
      value={filter === undefined ? "all" : String(filter)}
      options={hasAllFiles ? fileTypes : [...fileTypes, { value: "all", label: t`All Files` }]}
      testID={`${testID}-filter`}
      onChange={value => view.changeFilter(value === "all" ? undefined : Number(value))}
    />
  );
  const options = (showPath || (name === undefined && fileType)) && (
    <Options role="none" $layout={isSimple ? "simple" : "full"}>
      {showPath && (
        <Destination focusable testID={`${testID}-destination`}>
          <Path>{fullPath}</Path>
        </Destination>
      )}
      {name === undefined && fileType}
    </Options>
  );
  const fields = name !== undefined && (
    <SaveFields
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
      testID={testID}
      onFocusName={() => { dismiss(); links.focusName(); }}
      onChange={value => { dismiss(); changeName(value); }}
      onVisit={go}
      onSave={value => void confirm(undefined, value)}
    >
      {fileType}
    </SaveFields>
  );
  const save = name !== undefined && (
    <SaveActions
      isSimple={isSimple}
      isQuickLookOpen={!!item}
      canSave={canConfirm && !isReplacing}
      action={isFolder ? t`Open Folder` : reviewDestination ? t`Review` : acceptLabel || t`Save`}
      testID={testID}
      onToggle={() => setSimple(false)}
      onSave={() => void confirm()}
      onCancel={cancel}
    />
  );

  return (
    <CommandWindow registry={registry}>
      <WindowFrame
        title={title}
        isAppWindow={isAppWindow}
        onClose={cancel}
        width={isSimple ? simpleWidth : 980}
        height={isSimple ? simpleHeight : 600}
        toolbar={isSimple ? undefined :
          <FilesToolbar
            title={folder}
            search={search}
            canFind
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
        {isSimple ? <>{fields}{options}{save}</> : (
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
              {fields && (
                <NameCard role="none">
                  <WindowContent testID={`${testID}-name-card`}>{fields}</WindowContent>
                </NameCard>
              )}
              <Body role="none">
                <WindowContent testID={`${testID}-content`}>
                  <CommandScope name="table" isFocusScope className="grow">
                    <DialogTable
                      title={folder}
                      contentKey={navigation.contentKey}
                      rows={view.rows}
                      readOnlyFiles={view.readOnlyFiles}
                      selected={drawn}
                      previewName={item && preview?.name}
                      direction={state.direction}
                      emptyText={!snapshot ? t`Opening folder…` : snapshot.error ? t`Can’t open this folder`
                        : isMatching ? t`Filtering…` : search || (filter !== undefined && snapshot.entries.length > 0)
                          ? t`No matches` : t`This folder is empty`}
                      allowsSeveral={view.allowsSeveral}
                      picksFolders={picksFolders}
                      canOpen={canOpen}
                      isSweeping={isSweeping}
                      testID={`${testID}-table`}
                      isDisabled={row => row.kind === "other" || links.isDisabled(row.name)
                        || (name !== undefined && row.kind === "file" && !isTextName(row.name))}
                      picture={view.picture}
                      onRowsInView={view.onRowsInView}
                      onSelect={change}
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
                    {access ? (
                      <Access role="none">
                        <Checkbox
                          isChecked={canChooseAccess && access === "save"}
                          isDisabled={!canChooseAccess}
                          size="large"
                          testID={`${testID}-access`}
                          onChange={isChecked => view.changeAccess(isChecked ? "save" : "read")}
                        >
                          {picksFolders ? t`${plural(selectedCount, {
                            _0: "Allow changes in this folder",
                            one: "Allow changes in this folder",
                            other: "Allow changes in these folders",
                          })}` : t`${plural(selectedCount, {
                            _0: "Allow changes to the original file",
                            one: "Allow changes to the original file",
                            other: "Allow changes to the original files",
                          })}`}
                        </Checkbox>
                      </Access>
                    ) : (
                      <Hint>{drawn.length > 1 ? t`${plural(selectedCount, { one: "# item selected", other: "# items selected" })}`
                        : drawn.length ? destinationName(drawn[0]) : picksFolders ? folder : t`Choose a file`}</Hint>
                    )}
                    <Button size="large" isCancel={!item} onPress={cancel} testID={`${testID}-cancel`}><Tr>Cancel</Tr></Button>
                    <Confirm role="none">
                      <Button variant="primary" size="large" isDefault isDisabled={!canConfirm} testID={`${testID}-open`} onPress={() => void confirm()}>
                        {opensFolder ? t`Open Folder`
                          : picksFolders && !selectedCount && path ? t`Choose This Folder`
                          : acceptLabel || (picksFolders ? t`${plural(selectedCount, {
                            _0: "Choose Folder", one: "Choose Folder", other: "Choose Folders",
                          })}` : t`Open`)}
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
              loss="warned"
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
