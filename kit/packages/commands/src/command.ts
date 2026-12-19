// A command: what an app can do, declared once, with no behaviour in it (docs/commands.md,
// "Declaring commands"). Its behaviour is supplied by whatever part of the interface is on screen
// (useCommandHandler); its shortcuts live in a table beside the declarations (shortcuts.ts).

//
// Types.
//

/** The type of a command's input, carried by the declaration and never present at run time. */
export interface InputType<I> {
  readonly __input?: (input: I) => void;
}

/** A declared command: a dotted id, a title, and the type of its input (`void` for none). */
export interface Command<K extends string = string, I = any> {
  readonly id: K;
  readonly title: string;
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

/** What declares a command besides its id. */
export interface CommandDeclaration<I> {
  /** In title case, as a menu item shows it (D63). Written in English where it is declared, so
   *  that the localization's extraction finds it (D95): only `titleOf` reads it. */
  readonly title: string;
  /** `input<T>()`: the command takes a value of type T (which tab, which place). */
  readonly input?: InputType<I>;
}

//
// Constants.
//

// Dotted words: `file.new-folder`, `go.back`, `edit.copy`. The first word is the menu or area.
const ID = /^[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)+$/;

/** Declares a command. Its id is dotted (`file.new-folder`); a typed input is `input<T>()`. */
export function command<const K extends string, I = void>(id: K, declaration: CommandDeclaration<I>): Command<K, I> {
  if (!ID.test(id)) {
    throw new Error(`kit: commands: "${id}" is not a command id: dotted lower-case words, such as "file.new-folder"`);
  }
  if (!declaration.title.trim()) {
    throw new Error(`kit: commands: ${id} has no title`);
  }
  return Object.freeze({ id, title: declaration.title, hasInput: declaration.input !== undefined });
}

/** Marks a command's input type: `command("go.place", { title: "Go to Place", input: input<{ place: string }>() })`. */
export function input<I>(): InputType<I> {
  return {};
}

/** A command's title as shown. The one place a title is read, so that localization (D95) has one
 *  place to change. */
export function titleOf(c: Command): string {
  return c.title;
}
