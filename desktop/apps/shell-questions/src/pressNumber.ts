// The number by which the compositor is asked about a press, one count for all the questions. The
// compositor keeps its last word on a press by this number, and the feed tells a change of that word by
// the number alone: a number that was used before, by another question or by the program that ran
// before this one, is never heard again, and an old word on it could be taken for the new one. So the
// count starts at a number of this run's own, and no two questions share one.
let last = 0x40000000 + Math.floor(Math.random() * 0x40000000);

export const nextPress = (): number => ++last;
