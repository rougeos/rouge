// The palette: one field for a tab, a pinned tab, a bookmark, an address or a command. The marked
// row is kept by what it does, not by its place, and Return runs what that is now (T2243).
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { Column, Icon, Popover, Pressable, Row } from "@rouge-kit/components";
import { cornerDownLeft, search, type Icon as IconData } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

export interface Action {
  readonly id: string;
  readonly icon: IconData;
  readonly title: string;
  readonly detail: string;
  readonly keywords?: string;
  readonly run: () => void;
}

//
// Props.
//

interface CommandPaletteProps {
  /** The present address, in the field and selected as the palette opens. */
  readonly defaultQuery: string;
  /** Every row there can be; typing narrows them. */
  readonly actions: readonly Action[];
  /** What the text itself does: open that address, or search for those words. */
  readonly actionFor: (query: string) => Action;
  readonly onClose: () => void;
}

//
// Style.
//

const Panel = tiwi(Column)`
  w-[540px]
  gap-2
`;

const Query = tiwi(Row)`
  items-center
  gap-3
  px-2
  pt-1
  pb-3
  border-b
  border-line-1
  text-secondary
`;

const Input = tiwi.input`
  min-w-0
  flex-1
  text-lg
  bg-transparent
  border-0
  outline-none
  text-primary
  placeholder:text-secondary
  selection:bg-selection
`;

const Results = tiwi.scroll`
  max-h-[328px]
`;

const Choice = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  shrink-0
  items-center
  h-10
  gap-3
  px-3
  rounded-lg
  corner-continuous
  text-primary
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring

  ${{
    current: `bg-fill-2`,
  }}
`;

const Title = tiwi.text`
  flex-1
  min-w-0
  text-sm
  leading-5
  font-medium
  truncate
`;

const Detail = tiwi.text`
  max-w-[220px]
  text-xs
  leading-4
  text-secondary
  truncate
`;

//
// Component.
//

export const CommandPalette: FC<CommandPaletteProps> = props => {
  const { defaultQuery, actions, actionFor, onClose } = props;
  const [query, setQuery] = useState(defaultQuery);
  const [marked, setMarked] = useState<string>();
  const field = useRef<HostNode>(null);
  const chosen = useRef<HostNode>(null);
  // The address as it opened narrows nothing.
  const needle = query === defaultQuery ? "" : query.trim().toLocaleLowerCase().replace(/^https?:\/\//, "").replace(/\/$/, "");
  const matches = actions.filter(item => [item.title, item.detail, item.keywords].some(value => value?.toLocaleLowerCase().includes(needle)));
  // What begins with the text is what was meant; anything else comes after the text itself.
  const isMeant = (item: Action) => item.title.toLocaleLowerCase().startsWith(needle) || !!item.keywords?.toLocaleLowerCase().split(" ").includes(needle);
  const options = needle
    ? [...matches.filter(isMeant), actionFor(query), ...matches.filter(item => !isMeant(item))]
    : matches;
  const index = Math.max(0, options.findIndex(item => item.id === marked));
  const activate = (item: Action) => {
    onClose();
    item.run();
  };
  useLayoutEffect(() => {
    if (field.current) {
      native.focus(field.current);
    }
  }, []);
  useLayoutEffect(() => {
    if (chosen.current) {
      native.reveal(chosen.current);
    }
  }, [index, query]);

  return (
    <Popover anchor="cosmos-palette-spot" label={t`Command Palette`} testID="cosmos-palette" onClose={onClose}>
      <Panel role="none">
        <Query role="none">
          <Icon icon={search} size={19} />
          <Input
            ref={field}
            role="textbox"
            aria-label={t`Search or Enter Address`}
            placeholder={t`Find a tab, enter an address or run a command`}
            spelling="off"
            initialSelection={{ start: 0, end: defaultQuery.length }}
            value={query}
            keys={["ArrowDown", "ArrowUp", "Enter", "Escape"]}
            onChangeText={text => {
              setQuery(text);
              setMarked(undefined);
            }}
            onKeyDown={event => {
              if (event.key === "Escape") {
                onClose();
              } else if (event.key === "Enter") {
                if (options[index]) {
                  activate(options[index]);
                }
              } else if (options.length) {
                const by = event.key === "ArrowDown" ? 1 : -1;
                setMarked(options[(index + by + options.length) % options.length].id);
              }
            }}
          />
        </Query>
        <Results role="list" aria-label={t`Results`}>
          {options.map((item, i) => (
            <Choice
              key={item.id}
              ref={i === index ? chosen : undefined}
              label={t`${item.title}, ${item.detail}`}
              $current={i === index}
              isSelected={i === index}
              onPress={() => activate(item)}
            >
              <Icon icon={item.icon} />
              <Title>{item.title}</Title>
              <Detail>{item.detail}</Detail>
              {i === index && <Icon icon={cornerDownLeft} size={13} />}
            </Choice>
          ))}
        </Results>
      </Panel>
    </Popover>
  );
};
