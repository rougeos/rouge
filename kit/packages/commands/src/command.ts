// A command: what an app can do, declared once, with no behaviour in it (docs/commands.md,
// "Declaring commands"). Its behaviour is supplied by whatever part of the interface is on screen
// (useCommandHandler); its shortcuts live in a table beside the declarations (shortcuts.ts).
import type { Text } from "@rouge-kit/intl";

//
// Types.
//

/** The type of a command's input, carried by the declaration and never present at run time. */
export interface InputType<I> {
  readonly __input?: (input: I) => void;
}

/** A declared command: a dotted id (`file.newFolder`), a title, and the type of its input (`void` for none). */
export interface Command<K extends string = string, I = any> {
  readonly id: K;
  readonly title: Text;
  /** Whether it was declared with an input: then it runs only with one (docs/commands.md,
   *  "Inputs"), so a key, a bare menu item or a control without an input cannot run it. */
  readonly hasInput: boolean;
  readonly __input?: (input: I) => void;
}

/** A command's input type (`void` for none). */
export type InputOf<C> = C extends Command<string, infer I> ? I : never;

/** Whether a command takes an input, as a type: `true` or `false`. */
export type TakesInput<C> = [InputOf<C>] extends [void] ? false : true;

/** The arguments that run a command: none, or its input. */
export type InputArgs<C> = [InputOf<C>] extends [void] ? [] : [input: InputOf<C>];

/** The ids of a list of commands. */
export type IdsOf<L extends readonly Command<string, any>[]> = L[number]["id"];

/** A command id as the types see it: the id itself when it is `group.name` with each part
 *  starting lower case and holding only letters and digits (`file.newFolder`), and otherwise a
 *  message, so that a wrong id does not type-check (`command()` also refuses it at run time). */
export type CommandId<K extends string> = string extends K ? K : IsId<K> extends true ? K : `a command id is dotted, each part starting lower case and holding only letters and digits (file.newFolder): ${K}`;

type Lower = "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "i" | "j" | "k" | "l" | "m" | "n" | "o" | "p" | "q" | "r" | "s" | "t" | "u" | "v" | "w" | "x" | "y" | "z";
type Alnum = Lower | Uppercase<Lower> | "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9";
type IsRest<S extends string> = S extends "" ? true : S extends `${infer C}${infer R}` ? (C extends Alnum ? IsRest<R> : false) : false;
type IsPart<S extends string> = S extends `${infer C}${infer R}` ? (C extends Lower ? IsRest<R> : false) : false;
type IsParts<S extends string> = S extends `${infer P}.${infer R}` ? (IsPart<P> extends true ? IsParts<R> : false) : IsPart<S>;
type IsId<S extends string> = S extends `${string}.${string}` ? IsParts<S> : false;

/** What declares a command besides its id. */
export interface CommandDeclaration<I> {
  /** In title case, as a menu item shows it (D63): a message, `` t`New Folder` `` (D95, D217).
   *  Only `titleOf` reads it. */
  readonly title: Text;
  /** `input<T>()`: the command takes a value of type T (which tab, which place). */
  readonly input?: InputType<I>;
}

//
// Constants.
//

// Lower case and dotted, camelCase inside a part (D220): `file.newFolder`, `go.back`,
// `edit.selectAll`. The first part is the menu or area.
const ID = /^[a-z][a-zA-Z0-9]*(\.[a-z][a-zA-Z0-9]*)+$/;

/** The id as it should be written: each part's words joined in camelCase, starting lower case
 *  (`file.new-folder` and `File.New_Folder` are `file.newFolder`). */
function spelled(id: string): string {
  return id.split(".").map((part) => {
    const words = part.split(/[^a-zA-Z0-9]+/).filter(Boolean);
    const joined = words.map((w, i) => (i === 0 ? w : w[0]!.toUpperCase() + w.slice(1))).join("");
    return joined.slice(0, 1).toLowerCase() + joined.slice(1);
  }).filter(Boolean).join(".");
}

/** Declares a command. Its id is dotted, each part camelCase (`file.newFolder`); a typed input is
 *  `input<T>()`. */
export function command<const K extends string, I = void>(id: CommandId<K>, declaration: CommandDeclaration<I>): Command<K, I> {
  if (!ID.test(id)) {
    const fixed = spelled(id);
    const hint = ID.test(fixed) ? `: write "${fixed}"` : `, such as "file.newFolder"`;
    throw new Error(`kit: commands: "${id}" is not a command id (D220: lower case and dotted, at least two parts, each starting lower case and holding only letters and digits, camelCase inside a part)${hint}`);
  }
  if (!String(declaration.title).trim()) {
    throw new Error(`kit: commands: ${id} has no title`);
  }
  return Object.freeze({ id: id as K, title: declaration.title, hasInput: declaration.input !== undefined });
}

/** Marks a command's input type: `command("go.place", { title: "Go to Place", input: input<{ place: string }>() })`. */
export function input<I>(): InputType<I> {
  return {};
}

/** A command's title as shown: a message, formatted where it is drawn. The one place a title is
 *  read. */
export function titleOf(c: Command): Text {
  return c.title;
}
