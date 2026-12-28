// A name that whoever made or named a thing wrote: a stranger's text, as of a disk or a Bluetooth
// device. What every client of such names shares: printing one does not show it, it stands in an isolate
// without the characters that turn the direction of writing, so that it cannot reorder what is around
// it, and a second thing of the same name is told apart by its number.
import { t, type Text } from "@rouge-kit/intl";

export class StrangerName {
  readonly text: string;

  constructor(text: string) {
    this.text = text;
  }

  [Symbol.for("nodejs.util.inspect.custom")](): string {
    return `${this.constructor.name}(…)`;
  }
}

export const isolated = (text: string): string => `\u2068${text.replace(/[\u202A-\u202E\u2066-\u2069]/g, "")}\u2069`;

export const numbered = (name: Text, number: number): Text =>
  number > 1 ? t({ note: "Two things, such as disks or devices, have the same name: this is the second, third and so on" })`${name} (${number})` : name;
