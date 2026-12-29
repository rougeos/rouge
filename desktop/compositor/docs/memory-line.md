# What the desktop's question is told when memory runs out

When memory runs out the base's guard pauses the person's apps (D173, D197; `os/memory-guard`). It
answers the compositor alone, so the question's program (T2487) is told by the compositor, on its feed
(`src/feed.rs`), and gives its two orders there. This file has the lines; `src/paused.rs` keeps them.

**Who.** The piece whose file says `memory = NAMESPACE`, which needs `feed = yes`. The name is that of the
question's own layer surface. One program can draw other things too, and a press on those is no answer.

**Its surface** stands from the program's start, on the overlay level, with nothing in it, and takes no
pointer and no keyboard until the key comes: starting one then would need the memory that is missing.

- While there is no key it is left out of the picture: it costs a frame nothing.
- It is seen from the commit on in which it takes the keyboard while the key is there. Then it is over
  every other surface, also over one that was shown later. Only the locked screen is over it.
- It stands in the middle of the main screen, at the size that it asks for, whatever its anchors are.
- The rest of every screen is under a plain color, the library's `--color-scrim`, and takes no press.
  The compositor draws that.
- Paused apps get no pointer and no keyboard, so nothing else has to be taken from them for it.

## What it is told

The key `memory` of its state line, the one with `focus`, whole at each change. There is no such key while
nothing of the person's is paused, also where other people's apps are: they could do nothing about those. A program that starts while it stands has it in its first state line.

```json
{"memory":{"n":7,"enough":true,"others":536870912,"units":[
  {"id":"4711","app":"org.example.Draw","name":"app-org.example.Draw-1.scope","kind":"app","windows":2,"bytes":1073741824}]}}
```

| Key | What it is |
| --- | --- |
| `n` | The number of this state. One more at each change of what is paused, at each press on the question, and as it can be seen again. See "What it has drawn" |
| `enough` | `false`: memory is still short and pausing frees no more, so only ending one helps: after "go on" all would be paused again at once. `true` again once an end has made room |
| `units` | The person's own, the largest first, as the guard has them. 512 at most |
| `units[].id` | Text, for the order. It means nothing else |
| `units[].app` | The app's id, or `null` where the unit names none |
| `units[].name` | The unit's name, for one with no app: an environment, a service |
| `units[].kind` | `app`, `container`, `service` or `scope` |
| `units[].windows` | The windows it has here, dialogs not counted |
| `units[].bytes` | Its memory, in whole MiB |
| `units[].ending` | `true` from the order to end it until it is gone. Else there is no such key |
| `others` | What other people's take together, and never whose or which. No such key where they have none |

**While the screen is locked** it is `{"memory":{"locked":true}}` and nothing else: no list, no size.
A desktop behind another person's is locked too. Its question comes once its person has typed the password, with
what is paused by then, or not at all where all went on meanwhile (T2317).

## What it can say

| Line | What it does |
| --- | --- |
| `{"memory":"end","ids":["4711","4712"]}` | Ends those: an app can have several units. What is not saved in them is lost. A line has 512 bytes at most |
| `{"memory":"goOn"}` | All go on. The guard pauses again if memory is still short |

- **Each needs a press of the person's** on the question's surface, a key or a button, once for each press.
- **A press that began less than half a second after the question was seen** does nothing and is answered
  with nothing: it was meant for what stood there before. It is seen anew after the lock, and on the new
  surface of a program that has started again.
- **None is taken while the screen is locked.**
- One with no press, or that the guard refuses, is answered with `{"memory":"refused"}`. Of one that is
  taken the next state line tells.

## What it has drawn

Nothing else on any screen takes a press while the question is seen. So its program has a time to draw it.

- **`{"memory":"drawn","n":7}`** once its picture of the state 7 is committed, also where that is no other picture
  than before. The last number is enough: it stands for those before it.
- **After 20 s with a state that it has not drawn it is ended**, and started again as after any end. The question and
  the color over the screens go with it. The new one has the question in its first state line.
- One that started less than 60 s ago has until then.
- Nobody waits for it behind the lock, behind another session, or while the screens are off. Its time begins anew
  after that.
- The program ends itself 10 to 20 s after one of its threads hangs, and says which (T2211). This is for what that
  does not see: a process that gets no turn at all, or a question that nobody draws any more.
