// The Messages prototype's data: a fixture SQLite database of sixteen made-up people, one
// conversation with each, and their messages. One conversation is long (600 messages over two
// months), so the thread opens at its end with a long history above; the others run from a few
// messages to a few dozen, last written from a minute to a few weeks ago, and three have unread
// messages. Generated the same way every time (a seeded sequence), so pictures and tests repeat.
// No JSX here: it runs under plain Node for the unit tests.
import { initialsOf } from "@rouge-kit/components/person-initials";

/** The time the entry sees (`now`): the messages are set before it. */
export const NOW = "2026-01-15T16:40:00Z";
const NOW_S = Date.parse(NOW) / 1000;

/** The long conversation, first in the list. */
export const LONG = 1;
export const LONG_COUNT = 600;

/** Conversations with unread messages, and how many. */
export const UNREAD: Record<number, number> = { 2: 2, 5: 1, 9: 7 };

export const PEOPLE = [
  "Maya Okafor", "Theo Lindqvist", "Priya Raman", "Jonah Becker", "Lucia Ferreira", "Sam Whitaker", "Noor Haddad", "Felix Brandt",
  "Aiko Tanaka", "Ruth Adeyemi", "Marco Bellini", "Hannah Kowalski", "Omar Siddiqui", "Elena Petrova", "Will Carter", "Zoe Nguyen",
] as const;

/** How long ago each conversation's last message was written, in minutes (by conversation id). */
const LAST_AGO_MIN = [1, 12, 47, 95, 180, 340, 600, 1300, 1700, 2900, 4400, 6000, 8800, 14000, 26000, 41000];

const LINES = [
  "Are we still on for Thursday?",
  "Yes! See you there.",
  "Running about ten minutes late, sorry.",
  "No worries, I just got here myself.",
  "Did you see the draft I sent over this morning?",
  "Looks good to me. Two small notes on the second page, nothing urgent.",
  "Can you send me the address again?",
  "It's the one on the corner, across from the bakery with the green awning.",
  "Thanks!",
  "Sounds good.",
  "Haha, that's perfect.",
  "I'll call you after the meeting.",
  "Do you want me to pick anything up on the way?",
  "Just milk, and maybe some of those oranges if they look good.",
  "The train is delayed again, so I'll be on the next one. Save me a seat if you get there first, and order without me if the kitchen is about to close.",
  "Happy birthday! Hope the day is a good one.",
  "That's so kind, thank you. We're doing dinner on Saturday if you're around.",
  "I found the photos from the trip. Some of them are actually not bad.",
  "Send them over!",
  "Okay, booked. Two nights, checking in on the 14th.",
  "Can we move our call to tomorrow? Something came up this afternoon and I don't want to rush it.",
  "Of course. Same time?",
  "Same time works.",
  "Did the package arrive?",
  "It did, this morning. Everything was in it.",
  "I've been reading the book you lent me. I'm halfway through and I can't tell yet whether I like the main character, which I suspect is the point.",
  "It is. Keep going, the last third changes everything.",
  "Good luck today!",
  "On my way.",
  "Let me check and get back to you.",
  "The kids loved it, by the way.",
  "We should do that again before the summer.",
  "Agreed.",
  "Here's the list for the weekend: tent, two sleeping bags, the small stove, the blue cooler, rain jackets for everyone, and whatever snacks you think we'll actually eat.",
  "I can bring the stove and the cooler.",
  "Perfect, I'll handle the rest.",
  "Is it supposed to rain?",
  "Only on Sunday morning, then it clears.",
  "Talk soon.",
  "Thank you so much for today.",
];

/** Replies a person sends after a moment, in turn (the prototype's fake other side). */
export const REPLIES = [
  "Got it, thanks!",
  "Sounds good to me.",
  "Haha, yes.",
  "Let me think about it and get back to you tonight.",
  "Perfect.",
  "Sure, whenever suits you.",
];

export interface MessageRow {
  id: number;
  conversation: number;
  mine: 0 | 1;
  body: string;
  at: number;
  read: 0 | 1;
}

/** A small seeded sequence (the same numbers on every run). */
function lcg(seed: number) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

/** Every message, oldest first per conversation. */
export function buildMessages(): MessageRow[] {
  const rand = lcg(20260115);
  const out: MessageRow[] = [];
  let id = 1;
  PEOPLE.forEach((_, i) => {
    const conversation = i + 1;
    const count = conversation === LONG ? LONG_COUNT : 3 + Math.floor(rand() * 30);
    // Written backwards from the last message: gaps from a minute to two days.
    const times: number[] = [];
    let t = NOW_S - LAST_AGO_MIN[i]! * 60;
    for (let k = 0; k < count; k++) {
      times.push(t);
      const r = rand();
      t -= r < 0.6 ? 30 + Math.floor(rand() * 600) : r < 0.9 ? 3600 + Math.floor(rand() * 18000) : 86400 + Math.floor(rand() * 86400);
    }
    times.reverse();
    const unread = UNREAD[conversation] ?? 0;
    let mine = rand() < 0.5 ? 1 : 0;
    for (let k = 0; k < count; k++) {
      // Runs of one to three messages from each side.
      if (rand() < 0.55) mine = 1 - mine;
      const tail = count - k;
      // Unread messages are the last ones, and theirs.
      const theirs = tail <= unread;
      const m = (theirs ? 0 : tail === unread + 1 && unread > 0 ? 1 : mine) as 0 | 1;
      out.push({ id: id++, conversation, mine: m, body: LINES[Math.floor(rand() * LINES.length)]!, at: times[k]!, read: theirs ? 0 : 1 });
    }
  });
  return out;
}

const q = (s: string) => `'${s.replace(/'/g, "''")}'`;

/** The fixture as SQL, for the canvas's `db` setting. */
export function buildFixture(): string {
  const people = PEOPLE.map((name, i) => {
    return `(${i + 1}, ${q(name)}, ${q(initialsOf(name))})`;
  });
  const messages = buildMessages().map((m) => `(${m.id}, ${m.conversation}, ${m.mine}, ${q(m.body)}, ${m.at}, ${m.read})`);
  return [
    "CREATE TABLE people (id INTEGER PRIMARY KEY, name TEXT NOT NULL, initials TEXT NOT NULL);",
    "CREATE TABLE conversations (id INTEGER PRIMARY KEY, person INTEGER NOT NULL);",
    "CREATE TABLE messages (id INTEGER PRIMARY KEY, conversation INTEGER NOT NULL, mine INTEGER NOT NULL, body TEXT NOT NULL, at INTEGER NOT NULL, read INTEGER NOT NULL);",
    "CREATE INDEX messages_by_conversation ON messages (conversation, at, id);",
    `INSERT INTO people (id, name, initials) VALUES ${people.join(", ")};`,
    `INSERT INTO conversations (id, person) VALUES ${PEOPLE.map((_, i) => `(${i + 1}, ${i + 1})`).join(", ")};`,
    `INSERT INTO messages (id, conversation, mine, body, at, read) VALUES ${messages.join(", ")};`,
  ].join("\n");
}

export const FIXTURE = buildFixture();
