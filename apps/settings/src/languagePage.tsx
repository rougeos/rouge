import { useState, type FC } from "react";
import {
  Button, Column, Dialog, IconButton, Menu, Row, Section, SectionRow, type MenuEntry,
} from "@rouge-kit/components";
import { ellipsis, plus } from "@rouge-kit/icons";
import { isolated, type Accounts, type AccountsService, type keyboard } from "@rouge-kit/system";
import { languageTag, t, Tr, useLocale, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { LocaleDialog } from "./localeDialog.tsx";
import { localeKey, localeNames, tagOfLocale } from "./locales.ts";
import { TypingLanguages } from "./typingLanguages.tsx";
import { useImageLocales } from "./useImageLocales.ts";
import { useLanguageSettings, type LanguageChoice, type Session } from "./useLanguageSettings.ts";

//
// Types.
//

/** What is being chosen, and the account's revision as the person saw it then. */
interface Asked {
  readonly kind: "language" | "more" | "formats" | "computer";
  readonly revision: number;
}

//
// Constants.
//

const MAX_MORE = 8;

// A made-up moment that tells the order of day and month, and a 12 from a 24 hour clock.
const EXAMPLE = Date.UTC(2026, 11, 31, 16, 40);
const EXAMPLE_NUMBER = 1234567.89;

//
// Props.
//

export interface LanguagePageProps {
  readonly accounts: Accounts;
  readonly accountsService: Pick<AccountsService, "change">;
  readonly keyboardSettings: typeof keyboard.settings;
  /** The system's folder of locales. */
  readonly localesFolder: string;
  readonly session: Session;
}

//
// Style.
//

const Group = tiwi(Column)`
  w-full
  gap-fields
`;

const Actions = tiwi(Row)`
  justify-end
  gap-controls
`;

//
// Component.
//

// The language, further languages and formats of the person's account, and the languages they type
// in. The first three count from the next sign-in, and nothing here signs anyone out.
export const LanguagePage: FC<LanguagePageProps> = props => {
  const { accounts, accountsService, keyboardSettings, localesFolder, session } = props;
  const { status, revision, language, moreLanguages, formats, computerLanguage, isLanguageWaiting, isMoreWaiting,
    isFormatsWaiting, canChange, isPending, unsaved, onSave, onDiscard } = useLanguageSettings(accounts, accountsService, session);
  const image = useImageLocales(localesFolder);
  const tag = languageTag(useLocale().language);
  const [asked, setAsked] = useState<Asked>();

  if (status !== "ready" || revision === undefined) {
    return (
      <>
        <Section testID="settings-language">
          <SectionRow testID="settings-language-status" isStatus
            label={status === "noService" ? t`Language settings unavailable`
              : status === "signInAgain" ? t`Sign in again to see your language settings`
              : t`Language settings unknown`} />
        </Section>
        <TypingLanguages accounts={accounts} keyboardSettings={keyboardSettings} />
      </>
    );
  }

  const nameOf = (locale: string) => isolated(localeNames(locale, tag).name);
  const effective = language ?? computerLanguage;
  const formatsTag = tagOfLocale(formats ?? effective ?? "");
  const example = formatsTag && Intl.DateTimeFormat.supportedLocalesOf([formatsTag]).length > 0 ? formatsTag : undefined;
  const isListed = image.status === "listed";
  const canChoose = canChange && isListed;
  const others = image.locales.filter(locale => !effective || localeKey(locale) !== localeKey(effective));
  const removed = new Intl.ListFormat(tag).format(moreLanguages.map(nameOf));
  const listNote = image.status === "unreadable" ? t`The list of languages could not be read.` : undefined;

  // Choosing the computer's language takes further languages away, which is asked first. A language
  // that was a further one moves from there.
  function chooseLanguage(next: string, seen: number) {
    if (next === "computer") {
      if (moreLanguages.length > 0) {
        setAsked({ kind: "computer", revision: seen });
      } else if (language !== undefined) {
        onSave({ language: next }, seen);
      }
      return;
    }
    const rest = moreLanguages.filter(other => localeKey(other) !== localeKey(next));
    if (next !== language) {
      onSave(rest.length === moreLanguages.length ? { language: next } : { language: next, moreLanguages: rest }, seen);
    }
  }

  function onRowAction(locale: string, action: string) {
    const from = moreLanguages.indexOf(locale);
    const rest = moreLanguages.toSpliced(from, 1);
    onSave({ moreLanguages: action === "remove" ? rest : rest.toSpliced(action === "up" ? from - 1 : from + 1, 0, locale) }, revision!);
  }

  const wordsOfChoice = ({ language: chosen, moreLanguages: more, formats: region }: LanguageChoice): Text => {
    if (region !== undefined) {
      const regionName = nameOf(region);
      return region === "language" ? t`Region: Follow the Language` : t`Region: ${regionName}`;
    }
    if (chosen === "computer") {
      return t`Language: The Computer’s Language`;
    }
    if (chosen !== undefined) {
      const name = nameOf(chosen);
      return t`Language: ${name}`;
    }
    const list = more && new Intl.ListFormat(tag).format(more.map(nameOf));
    return list ? t`Other Languages: ${list}` : t`Other Languages: None`;
  };

  return (
    <>
      <Section testID="settings-language" isStatus
        note={isPending ? t`Saving…` : listNote ?? t`A new language or region is used from the next time you sign in.`}>
        <SectionRow label={t`Language`} testID="settings-language-own"
          value={language !== undefined ? nameOf(language) : t`The Computer’s Language`}
          detail={isLanguageWaiting ? t`Waits until you sign in again`
            : language === undefined && computerLanguage !== undefined ? nameOf(computerLanguage) : undefined}>
          <Button label={t`Change Language`} isDisabled={!canChoose} testID="settings-language-change"
            onPress={() => setAsked({ kind: "language", revision })}>
            <Tr>Change…</Tr>
          </Button>
        </SectionRow>
      </Section>
      {unsaved && (
        <Section title={t`Not Saved`} testID="settings-language-unsaved" isStatus
          note={unsaved.reason === "changed" ? t`Your account changed elsewhere. Look at what is saved, then try again.`
            : unsaved.reason === "notKnown" ? t`The accounts service couldn’t confirm the change.`
            : unsaved.reason === "busy" ? t`The accounts service is busy. Try again later.`
            : t`The change could not be saved.`}>
          <SectionRow label={wordsOfChoice(unsaved.choice)} testID="settings-language-choice">
            <Button isDisabled={!canChange} testID="settings-language-discard" onPress={onDiscard}><Tr>Discard</Tr></Button>
            <Button isDisabled={!canChange} testID="settings-language-retry"
              onPress={() => unsaved.choice.language !== undefined ? chooseLanguage(unsaved.choice.language, revision) : onSave(unsaved.choice, revision)}>
              <Tr>Try Again</Tr>
            </Button>
          </SectionRow>
        </Section>
      )}
      <Group role="none">
        <Section title={t`Other Languages`} testID="settings-language-more" isStatus
          note={isMoreWaiting && moreLanguages.length > 0 ? t`This list waits until you sign in again.`
            : language === undefined ? t`Choose a language of your own to add others.`
            : t`Apps that lack your language use the first of these that they have.`}>
          {moreLanguages.length === 0 ? <SectionRow label={t`None`} testID="settings-language-none" /> : null}
          {moreLanguages.map((locale, at) => {
            const { name, own } = localeNames(locale, tag);
            const shown = isolated(name);
            const options = t`Options for ${shown}`;
            const entries: MenuEntry[] = [
              { value: "up", label: t`Move Up`, isDisabled: at === 0 },
              { value: "down", label: t`Move Down`, isDisabled: at === moreLanguages.length - 1 },
              { separator: true },
              { value: "remove", label: t`Remove` },
            ];
            return (
              <SectionRow key={locale} label={shown} detail={own && isolated(own)} testID={`settings-language-more-${locale}`}>
                <Menu label={options} entries={entries} align="end" testID={`settings-language-menu-${locale}`}
                  onAction={action => onRowAction(locale, action)}
                  trigger={<IconButton label={options} icon={ellipsis} isBare isDisabled={!canChange} />} />
              </SectionRow>
            );
          })}
        </Section>
        <Actions role="none">
          <Button icon={plus} testID="settings-language-add"
            isDisabled={!canChoose || language === undefined || moreLanguages.length >= MAX_MORE}
            onPress={() => setAsked({ kind: "more", revision })}>
            <Tr>Add Language</Tr>
          </Button>
        </Actions>
      </Group>
      <Section title={t`Formats`} testID="settings-language-formats">
        <SectionRow label={t`Region`} testID="settings-language-region"
          value={formats !== undefined ? nameOf(formats) : t`Follows the Language`}
          detail={isFormatsWaiting ? t`Waits until you sign in again` : undefined}>
          <Button label={t`Change Region`} isDisabled={!canChoose} testID="settings-language-region-change"
            onPress={() => setAsked({ kind: "formats", revision })}>
            <Tr>Change…</Tr>
          </Button>
        </SectionRow>
        {example !== undefined && (
          <>
            <SectionRow label={t`Date`} testID="settings-language-date"
              value={isolated(new Intl.DateTimeFormat(example, { year: "numeric", month: "numeric", day: "numeric", timeZone: "UTC" }).format(EXAMPLE))} />
            <SectionRow label={t`Time`} testID="settings-language-time"
              value={isolated(new Intl.DateTimeFormat(example, { hour: "numeric", minute: "2-digit", timeZone: "UTC" }).format(EXAMPLE))} />
            <SectionRow label={t`Number`} testID="settings-language-number"
              value={isolated(new Intl.NumberFormat(example).format(EXAMPLE_NUMBER))} />
          </>
        )}
      </Section>
      <TypingLanguages accounts={accounts} keyboardSettings={keyboardSettings} />
      {asked?.kind === "language" && (
        <LocaleDialog title={t`Choose Your Language`} confirmLabel={t`Choose`} testID="settings-language-dialog"
          first={{ value: "computer", title: t`The Computer’s Language`, accessory: computerLanguage && nameOf(computerLanguage) }}
          locales={image.locales} defaultValue={language ?? "computer"} onCancel={() => setAsked(undefined)}
          onChoose={value => {
            setAsked(undefined);
            chooseLanguage(value, asked.revision);
          }} />
      )}
      {asked?.kind === "more" && (
        <LocaleDialog title={t`Add a Language`} confirmLabel={t`Add`} testID="settings-language-dialog" first={undefined}
          locales={others.filter(one => !moreLanguages.some(other => localeKey(other) === localeKey(one)))}
          defaultValue={undefined} onCancel={() => setAsked(undefined)}
          onChoose={value => {
            setAsked(undefined);
            onSave({ moreLanguages: [...moreLanguages, value] }, asked.revision);
          }} />
      )}
      {asked?.kind === "formats" && (
        <LocaleDialog title={t`Choose Your Region`} confirmLabel={t`Choose`} testID="settings-language-dialog"
          first={{ value: "language", title: t`Follow the Language`, accessory: effective && nameOf(effective) }}
          locales={image.locales} defaultValue={formats ?? "language"} onCancel={() => setAsked(undefined)}
          onChoose={value => {
            setAsked(undefined);
            if (value !== (formats ?? "language")) {
              onSave({ formats: value }, asked.revision);
            }
          }} />
      )}
      {asked?.kind === "computer" && (
        <Dialog title={t`Use the Computer’s Language?`} loss="chosen" confirmLabel={t`Use It`} testID="settings-language-clear"
          description={t`Your other languages are removed: ${removed}. Your region stays as it is.`}
          onCancel={() => setAsked(undefined)}
          onConfirm={() => {
            setAsked(undefined);
            onSave({ language: "computer", moreLanguages: [] }, asked.revision);
          }} />
      )}
    </>
  );
};
