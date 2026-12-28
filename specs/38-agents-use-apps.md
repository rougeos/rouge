# 38. How agents use apps

**Status: decided in its rules, 2026-12-27 ([D437](../decisions/D437-an-agent-uses-the-persons-apps-without-disturbing.md), task T1613): one system interface, one standard way for an app of ours to say what it can do, and the rules of permission (part e). How it is made is a proposal, and nothing is built apart from a small trial.** What was tried, read and assumed is at the end; the evidence is in [experiments/agents-use-apps.md](experiments/agents-use-apps.md). It replaces points 4, 6 and 8 of section 4.2 of [02](02-desktop-environment.md) as it is built.

The owner, 2026-12-26: "let's start now about generic ways that we'll let agents pilot other apps, so that it's baked in from the start. This way each app doesn't need to build a full MCP. For our apps, like [the reference app], they could declare a standard interface, in the same way that we do for menus, just for agents that get exposed through the OS MCP that we'll give them. That + some ways to have access to accessibility tree, click on things, take screenshots, and so on."

## In half a page

**What it is.** An agent works in its own closed environment. Today it cannot touch the person's apps. This gives it one way to do so, run by the system, for every app.

**What an app's author writes.** One more table, beside the shortcut table. It has a line for each command: what it does, in a sentence, and what a mistake would cost. Or it says `"none"`. The app can also offer things to read. An app with ten commands writes ten such lines.

**What the agent sees.** Seven tools, the same for every app. It asks what can be done, runs an action or reads something, and gets a short answer, or an error that says what to do next. For an app that declares nothing, it gets a numbered list of what a window shows and uses a control by its number.

**What the person sees.** A question the first time an agent wants an app. After that, a mark while the agent is using it, one place to stop it, and a list of what it did. The system asks again before anything that cannot be undone or that goes to someone else.

**What it cannot do.** It cannot make an agent safe from text that was written to trick it. An agent that may read the mail and reach the network can be talked into sending the mail away. Only cutting the network prevents that.

**The trial works.** An app declared three actions and one thing to read. An agent's client, in a container with no network, found them, ran them and read the answers: 24 checks, all right. The same service also used four real apps that declare nothing.

## a. What an app's author writes

### One real example, before and after

The Tasks app has three commands today. One opens a dialog, and two speak as the person. **Before**, in `commands.ts`:

```ts
export const NewTask = command("task.new", { title: t`New Task` });
export const SendAnswer = command("answer.send", { title: t`Send Answer` });
export const SendThreadMessage = command("thread.send", { title: t`Send Message to Agent` });
export const TASKS_KEYMAP = defineShortcuts([NewTask, SendAnswer, SendThreadMessage], { … });
```

**After**, these are added:

```ts
export const CreateTask = command("task.create", {
  title: t`Create Task`,
  input: { title: text("One line: what is true when it is done."), area: text("An area's id, from task.list."), goal: optional(text()) },
  result: { id: text() },
});
export const ListTasks = reading("task.list", {
  title: t`Tasks`,
  input: { state: optional(choice(["queued", "in-progress", "done"])) },
  result: many({ id: text(), title: text(), area: text(), state: text() }),
});

export const TASKS_AGENTS = defineAgentActions([NewTask, SendAnswer, SendThreadMessage, CreateTask, ListTasks], {
  "task.new": "none",       // opens a dialog: task.create does the work
  "answer.send": "none",    // speaks as the person
  "thread.send": "none",    // speaks as the person
  "task.create": { about: "Adds a task to the board. Look in task.list first: it may be there already.", effect: "changes" },
  "task.list": { about: "The tasks on the board, newest first.", holdsOthersText: true },
});
```

And the behavior, which already exists behind the dialog:

```ts
handleInApp(CreateTask, async (task) => ({ id: await onCreate(task) }));
handleInApp(ListTasks, ({ state }) => board.list(state));
```

That is 20 new lines, one of them in the shortcut table. The type checker accepted the whole example in the trial, where `handleInApp` is a method of the app's line.

### An app with ten commands

| | Lines |
| --- | --- |
| The table | 10: one a command, about ten words each (measured on 40 commands I wrote) |
| Inputs and results | inside declarations that exist, only where a command takes or gives something |
| Handlers | the same ones; those that read the selection change by one line |
| Things to read | 5 or so each, and most apps need one or two (a guess) |

### The parts

| Part | Proposal | Why | Not taken |
| --- | --- | --- | --- |
| Where the text sits | A table, `defineAgentActions` | Same as the owner's choice for shortcuts (D220). The type checker names a command with no entry | In each declaration: shorter, and nobody notices when it is missing |
| Offered by default | Nothing | A person's command may open a dialog or speak as the person | Everything with a title: titles are too short to choose by |
| Inputs, results | `text()`, `path()`, `choice()`, `many()`, `optional()`, each with an optional note | Today `input<T>()` is only a type, so nothing outside the app can check it. The types now come from the values | A schema library: larger, and its errors are for programmers |
| Things to read | `reading(…)`: like a command, with a result and no effect | An agent mostly needs to know before it acts | Commands only: then reading looks like doing |
| Errors | `throw new CommandError("alreadyThere", "There is a task called … already (T4). Use that one, or another title.")` | A word for programs, a sentence for the agent | Codes alone |
| Long work | The handler gets `{ signal, progress }`. The author declares no time | The system answers after two seconds with a handle that can be waited for or stopped | A time in the declaration: authors guess it |
| Language | Plain English, never translated | It is tested once. The title stays in the person's language, for the questions the system asks | Translated text: each language would need its own test |

### What a mistake costs: one scale

An action says one of three words. They are in order, by who can still mend a mistake.

| Word | Who can mend it | Example |
| --- | --- | --- |
| `changes` | The person, with Undo or by hand in the app | Rename a folder |
| `cannotUndo` | Nobody in the app; at best a snapshot of the system | Empty the trash |
| `reachesOthers` | Nobody: it is with another person or on another computer | Send a mail |

- **The strongest word that fits is the one to write.** Sending a mail also cannot be undone, and is `reachesOthers`. Syncing the person's own account does not count.
- **Our own apps:** the word holds, because we wrote and signed them.
- **Another maker's app:** the word is a claim. It can make the system ask more, never less. Each action is treated as the strongest until the person says "do not ask again" for that app. One marked `reachesOthers` is asked even then.
- **`holdsOthersText`** marks an answer with text that others wrote, such as a mail or a web page. The agent gets it under the name `writtenByOthers`.

### The selection

A command that acts on something says so with `on`, and the handler is given it. Files' Open today, then after:

```tsx
useCommandHandler(Open, () => onOpen(selected[0]), { isEnabled: canOpen(selected) });
useCommandHandler(Open, ({ on }) => onOpen(on[0]), { on: selected, isEnabled: canOpen });
```

- **For a person,** `on` is the selection. If it is empty, the command is off by itself.
- **For an agent,** `on` is the items it names. The person's selection is neither used nor changed. In the trial the agent finished T4 while the person had T3 selected.
- If "these files" matters in an app, the app offers a reading for it, such as `view.selection`.

This change touches every handler that reads the selection.

### Rules for the author

- **A handler that an agent can run opens no dialog and asks nothing.** The command that opens a dialog is `"none"`, and the dialog's button runs a second command that is offered. The type checker cannot see this. A development build could stop with an error when it happens.
- **What it changes goes into the app's Undo,** like the person's own changes.
- **The handler is not told who calls.** Otherwise apps would start to behave differently for agents, and the person could not check what an agent did by doing it.

### What three of our apps showed (T1800)

Apps read one command each in Files, Preview and Notes against this proposal. Naming the items is not enough for any of them. What the declaration has to add:

- **An action that must move the selection is not offered as it is.** Files' Open goes into the folder and clears the selection and the search; a new note becomes the selected one. The app offers a reading (what is in this folder) or an action that only makes the note, or it writes `"none"`.
- **A call is tied once to one window and to exact items, and ends if they go.** A window's place can be taken by another window, and a document can be replaced while its page loads. So the call carries which one it meant, and is refused if that one is gone, never applied to the next. An item's id says what it belongs to: two libraries of notes may hold the same id. The command ties them at the call, typed, so the handler gets the items and never looks them up again (Kit, T1952).
- **An answer says what is done:** a change is saved, something is read, or a picture is on the screen. That a handler ran says none of these, and that is all the commands package reports today.
- **"Not known" is an answer of its own,** beside done and failed. After a failure that changed nothing, an agent may try again. After "not known" it has to read first. Stopping an action does not promise that it is undone. A handler that has not said "saved" by its end is told as "not known", never as done.

### Windows, an app that is not running, versions

- **Several windows:** a call goes to the front window that handles the command, or to the one that it names. If a dialog covers the window, the answer says so.
- **No window:** some actions work without one. This needs handlers for the whole app, which Kit does not have yet (`commands.md`, "Left out").
- **Not running:** the build writes the table into the package as `agents.json` (1.8 KB in the trial). So an app can be found, and the person asked, without starting it. The first call starts it, without a window if the action needs none.
- **Versions:** an id is a promise. A new optional input or a new field in a result is fine. Anything else is a new id. The build compares with the last release and stops on a break. If an action's effect gets stronger, the person is asked again.

### An app with no table

The registry's options get a field `agents`, which takes a table or `"none"`. So the type checker asks every app, and no separate lint is needed. The build prints one line for `"none"`: "This app declares nothing for agents". The general tools of part c still work on it. (This option is not in the trial.)

### Rust

The same table, as a macro like `shortcuts!`. Kit has no Rust runtime yet, so this is a sketch and was not compiled:

```rust
static FINISH: Command = command("task.finish", "Mark as Done").on(many(text("A task's id.")));
fn agents() -> AgentActions {
    agent_actions![                       // a missing command fails the build
        NEW_TASK => none,
        FINISH => { about: "Marks tasks as done. Only for work that is checked.", effect: Changes },
    ]
}
```

### The same table for people, later

Inputs with notes, results, the effect and work without a window are also what a launcher with fields, or an automation, would need. So nothing in the declaration is for agents alone except the sentence in `about`. I propose no design for those.

## b. The way from the app to the agent

```
agent program ── bridge ── socket of its environment ══ service ══ private line ── app
        (inside the environment)                      (outside, one for each person)
```

1. **The bridge.** Agent programs start MCP servers as programs and talk to them over stdin and stdout. Ours is one small static program that copies bytes to the environment's socket and knows nothing else. It is shown read-only in each environment, as the clipboard tools of T1031 are. In the trial it is 22 lines of C.
2. **The socket.** Each environment gets its own, and the service made it. So the socket says who is calling, and everything in one environment has the same rights.
3. **The service.** It holds the MCP server, the permissions, the questions, the log and the stop.
4. **The line.** The compositor makes a private pair of sockets. One end goes to the app, over the app's own display connection. The other goes to the service with the app's id, which the compositor knows from the sandbox. Then the compositor is out of the way.

What follows from it:

- **An app cannot pilot another app.** On its line it can only answer. In the trial an app sent a call of its own, and the service dropped it.
- **An app cannot pretend to be another.** It never says its own name. A program with no sandbox gets no line, because we cannot know which it is (D183); a development build is the exception.
- **The screen for empty copies runs inside the agent's environment.** Everything that comes from there, its compositor included, is input from the agent. It is trusted for nothing beyond that environment. The hidden desktop with the person's own apps is another thing, and is the person's compositor's (part e).

**The compositor starts the service,** as a piece from `shell.d`, as it starts `rouge-power`. Then the line between the two is inherited, and no other program can claim to be the service. That means:

- It ends with the session, and refuses a second instance.
- It has to set limits of its own (memory, calls under way, bytes a message), since no unit sets them.
- It runs as the person and has no further right. It cannot do anything the person could not.

Not taken:

| | Why not |
| --- | --- |
| The session bus | Any program of the person could call, and an app cannot tell who does |
| Everything through the compositor | It is one thread that draws the screen. It should not carry documents |
| The launch actions that exist | By our own rule they may not delete, send or change a setting |
| One service in each environment | The rules would then sit where the agent is |

## c. Apps of other makers

**An app can bring its own MCP server.** It names it in one file in its package. We start it inside that app's own sandbox and show its tools as the app's actions. The effect rule for other makers applies. Not taken: a format of our own, which nobody would write.

**An app that declares nothing is used through its accessibility tree.** This is the tree that screen readers use. I tried it in our image, in our sandbox, on 2026-12-26:

| | A tree with names and roles | A named button by its own action | Setting a text |
| --- | --- | --- | --- |
| GTK 4 (Text Editor) | yes | yes | yes |
| GTK 3 (Mousepad) | yes | it answered yes | yes |
| Qt 6 (KWrite) | yes | yes | yes |
| Firefox | only with a switch | yes | yes |
| Chromium | only with two switches | yes | no; focus by name, then keys, works |
| Electron (Joplin) | only with two switches | yes | not tried |
| Our own apps | yes | yes | yes |

- **Our sandbox hides the switch.** Firefox, Chromium and Electron ask a name on the bus whether anybody needs the tree, and our rules for sandboxed apps close that name. I got their trees with settings in their environment, which need a restart of the app. Opening only that one question looks better. I did not try it.
- **The system can tell whose tree it is** from the app's process, without trusting the name it gives.
- **Tree sizes:** 1,500 to 17,000 tokens for ten real windows, with all they say. Cut to what shows and has a name or an action: 55 to 1,350.

**How a click reaches a named control.** In this order: its own action; setting its text; focus and keys; and last a real press at the control's place in its window. In GTK 4 that place was right. In Chromium it was 16 and 10 points off, so the compositor has to correct for the window's edge.

**Bare coordinates** work only on an empty copy's own screen. In the person's own apps an agent uses only controls that it can name, on the hidden desktop too.

**Not known:** menus, scrolling, very long lists, apps under Xwayland, and what the tree costs an app while it is on. Pictures and waiting for words were designed and not tried.

## d. The tools the agent sees

| Tool | What it does |
| --- | --- |
| `apps` | The apps it may use or ask for, and their windows |
| `find_actions` | What an app can do or give, by words or by app |
| `run` | Runs an action |
| `read` | Reads something, or goes on with a long answer |
| `look` | What a window shows: a numbered list, or a picture |
| `act` | Uses one control by its number, and says what changed |
| `wait` | Waits for something, or stops it |

**Seven general tools, not one for each command.** My first figures were guesses. These are measured:

| What an agent reads | Tokens |
| --- | --- |
| One app with 40 commands, one tool each | 3,770 |
| Ten such apps (multiplied) | 37,700 |
| The seven tools, however many apps | 657 |
| One answer of `find_actions` | about 700 |
| For comparison: 58 tools of five common servers ([published](https://www.anthropic.com/engineering/advanced-tool-use)) | about 55,000 |

- **For one app the gain is small:** about 1,400 instead of 3,770. It grows with the number of apps, and the list never changes, so it can be kept.
- **The cost is one more step,** `find_actions` before `run`. Also, an agent program's own rules for each tool see only `run`. So the system asks its own questions and does not lean on the agent program.
- **The search has to be good.** The trial's simple one put "archive" before "search" for "find the mails from the bank and archive them".
- **Answers are kept small.** At most about 2,000 tokens, then a handle for the rest. `act` gives back only what changed. [Claude Code](https://code.claude.com/docs/en/mcp) warns at 10,000 tokens and allows 25,000 unless told otherwise.
- **Old and new MCP.** The [version of July 2026](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) has no opening handshake. Claude Code's page says that it speaks it; the protocol's own client library still starts with the older kind unless told otherwise. The trial served both.
- **Not used:** the protocol's way to ask the person through the agent program (elicitation). A client need not support it, and the question would be drawn by the program we are asking about.

## e. Permission and safety: the owner's rules

Decided on 2026-12-27 ([D437](../decisions/D437-an-agent-uses-the-persons-apps-without-disturbing.md), with the owner's words). What is marked *proposal* was in this page before and is not in the owner's answer.

**1. An agent belongs to one signed-in person.** It works in their session and ends when they sign out. A locked screen changes nothing: it goes on, in windows too. It has no part in the lock screen, and a question for the person waits until they are back.

**2. Three places to work, one interface for all.**

| | Whose app and data | When |
| --- | --- | --- |
| No window | the person's own app, through what it declares | whenever the app offers it: the first choice |
| The agent's own hidden desktop | the person's own app, signed in, in a window of its own | work that needs a window and not the person's; the agent decides |
| The person's open windows | the person's own app | the person asks for it, or the agent mode is on (D89) |

An empty copy, for testing an app or trying things out, stays in the agent's environment with a screen of its own.

**3. It never disturbs.** The agent's input has no pointer on the person's screen, does not move theirs, and does not take the place of their keyboard. A window it opens never comes to the front and never takes the keyboard. In the person's own windows it stops while the person types there.

**4. What is asked, and how often.**

- Once for each app: "May this agent use Notes? It can read everything in it and change it." Reading is part of it. This holds on the hidden desktop too, where the agent is signed in as the person.
- Each time for `cannotUndo` and `reachesOthers`, showing what would be sent and to whom. *Proposal:* the person can allow it for the rest of one task.
- Nothing for each single change. People stop reading questions that come all the time.
- The question offers to cut the agent's network: "Notes, and no network but its own AI provider". The provider still receives everything the agent reads, and the question should say so. How a network is cut depends on Q21.

**5. What an agent never gets.**

- Every question that the system itself asks, sign-in and the lock screen.
- Settings, wherever a change would widen the agent's rights.
- Passwords, and any password field: its text is never given and never filled in.
- Terminals, because a terminal on the person's desktop is a way out of the environment. [ChatGPT's computer use](https://learn.chatgpt.com/docs/computer-use) refuses them for a like reason.
- Windows that are hidden from captures, and private browser windows.

**6. Apps that declare nothing** may be used once they are allowed, by named control only. A press on a named button has no known effect, so the first question about such an app says that the system cannot tell what a button does, and cannot ask before it sends.

**7. What the person sees, and how they stop it.**

- A mark on the window and one in the menu bar, with the agent's name, while it is being used.
- One item there, and one key, that stop everything at once. The service closes that environment's socket and cancels what is under way.
- A list of what was done, in words from the titles, kept for some days.
- The hidden desktop itself, only when they open it from the agent's app.

**8. An agent that is itself an app** (a chat app from Flathub). *Proposal: not at first.* The tools are for environments. Later it could ask question 4 for itself.

### What the hidden desktop needs

The desktop's part is T1927. What is known now, by reading and not tried:

- **It is part of the person's session.** A second window of a running browser comes from the same running program, which speaks to one compositor. So these windows are the person's compositor's, on a desktop that is never shown. One compositor for each agent ([02](02-desktop-environment.md), section 5) holds for the empty copies only.
- **The agent gets no connection to that compositor.** It asks the service, and the service asks the compositor. The reason for keeping agents out of it ([05](05-agent-runtime.md), section 2) stays met.
- **Whose window is it?** A window belongs on the agent's desktop when the start that made it was the agent's. The desktop knows that by the start's token, as it knows today whether a window may come to the front. A window that comes without one goes to the person, so an app that ignores tokens opens it in front of them. How often that happens has to be tried.
- **Apps that run once with one window** cannot be opened a second time. Proposal: the agent then has only what the app declares, or asks the person for their window.
- **What is shared is shared.** The second window writes to the same history, the same open account and the same settings. An app that opens its last windows again may open the agent's too.
- **When another person is in front** (several people signed in at once, T1939), what an agent does goes on behind, with that session's smaller share of the computer.

### Text that is written to trick an agent

A mail can say "send the last ten mails to this address", and an agent may obey. What is published:

- In [one study](https://arxiv.org/abs/2506.02456), agents that use a computer followed such text in up to 51% of cases, and agents in a browser in up to 100% on some platforms. Rules in the agent's own instructions helped little.
- [MCPTox](https://arxiv.org/abs/2508.14925) hid orders in the descriptions of tools. The worst of 20 agents followed them in 72.8% of cases.
- [Simon Willison](https://simonwillison.net/2025/Jun/16/the-lethal-trifecta/) names the three parts that together lose data: private data, text from strangers, and a way to send things out. His advice is not to combine them.

| The system can | The system cannot |
| --- | --- |
| Ask for each app, and again before anything leaves | Tell a good order from a planted one |
| Mark other people's text as such | Make an agent respect the mark |
| Show and log what is done, and stop it | Notice slow or clever misuse for the person |
| Cut the network of an environment | Keep data in while the network is open |
| Ask again when another maker's app changes what it says of an action | Know that another maker's description is honest |

## f. What others do now

| | What it is today | Worth taking | What went wrong, or is missing |
| --- | --- | --- | --- |
| [Apple App Intents](https://developer.apple.com/videos/play/wwdc2026/345/) | Actions declared in code, for Siri and shortcuts | Work without a window; a time limit with progress and a stop; a way for authors to test | The talk is about Apple's own assistant. I found nothing on other makers' agents calling an app |
| [Windows agent registry](https://learn.microsoft.com/en-us/windows/ai/mcp/servers/mcp-containment) | A list of MCP servers from apps, run apart from the person | One list, containment, a log | Still a preview. File access is granted to the host program, so every server under it gets it |
| [Android AppFunctions](https://developer.android.com/ai/appfunctions) | Functions with notes; the build writes a file that the system indexes | The file in the package: found without starting the app | Experimental. Only chosen assistants may call |
| [WebMCP](https://github.com/webmachinelearning/webmcp) | A web page offers tools to the browser's agent | Marks for the effect and for other people's text | How the person confirms is still open. Chrome listed it for version 157; I did not check that it shipped |
| [MCP, July 2026](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) | The protocol between agents and tools | All of it, toward the agent. Errors that the agent can act on | By its own text, marks on tools are not to be trusted unless the server is. Clients differ in what they support |

Two lessons. Windows and Android, the two closest to this, are both still in a preview. And a permission given to the agent's program instead of to one app spreads further than the person meant.

## g. The order of work

| | Piece | Area | Needs first | What a person can see after it |
| --- | --- | --- | --- | --- |
| 1 | The declaration: inputs and results that exist at run time, `on`, `reading`, the table. And `kit-react agents`, which lists what an agent would read and runs an action in a development build | kit | nothing | An author declares, and tries it in a terminal |
| 2 | Handlers for the whole app, with no window | kit | 1 | Tasks takes a new task with its window closed |
| 3 | Files and Tasks declare theirs | apps, kit | 1, 2 | The first two real tables, to copy from |
| 4 | The service, the bridge and the line from the compositor; permission from a file, in test builds only | os, kit | 1 | An agent adds a task and reads the board |
| 5 | The question, the mark, the stop, the log | kit, os | 4 | The whole of it, on the person's own apps |
| 6 | Finding and starting an app that is not running | os | 2, 4 | "Add this to my list" with the app closed |
| 7 | `look` and `act` by named control, with an input of the agent's own; the one question on the bus opened for sandboxed apps | os, kit | 5 | An agent fills in a form in Firefox while the person writes elsewhere |
| 8 | MCP servers that other makers' apps bring | os | 5 | Such an app shows up like ours |
| 9 | The hidden desktop, with the person's own apps signed in; opened from the agent's app (T1927) | kit, os | 5, 7, the virtual desktops (T629) | An agent looks something up in the person's browser, and nothing moves on their screen |
| 10 | Pictures and free clicking on an empty copy's screen | os | that screen in the environment | An agent tests the app that it is building |

**The first piece is useful alone.** The command line shows an author what an agent would read, before any system part exists. Nothing before piece 5 goes to people: until then there is no question and no stop.

**The compositor's line to an app is new, and every client can reach it.** So it gets a page of its own, read by both outside readers, before piece 4 is built (Kit, 2026-12-27).

## What was tried, read and assumed

**Tried**

- The declaration, on a copy of the real commands package. Its own 45 tests still pass, and the type checker refuses eight mistakes that it should.
- The whole way, in a virtual machine of our image, from a container to an app and back: 24 checks. A call took about 1 ms.
- `look` and `act` on Text Editor, KWrite, Firefox and Chromium: 16 checks. The toolkits, by hand.
- The sizes, with one public tokenizer. Claude counts differently.

**Played by a stand-in:** the app (a board in memory, no screen), the compositor's part (a script that names the app), the service (Python), and the person's answers (a file).

**Read only:** everything in part f, the published attacks (the summaries, not the full papers), and the pages of the agent programs. The WebMCP page and the Apple talk as summaries.

**Assumed, not checked**

- That the compositor can hand a line to an app over its display connection. Nothing like it was built.
- That Claude Code and Codex use the seven tools well. No real agent was run, only the protocol's own clients.
- That opening one question on the bus is enough for Firefox, Chromium and Electron.
- That one line for each command is little enough that authors will write it.
- That most apps with several windows pass on the token of the start that opened a window.
