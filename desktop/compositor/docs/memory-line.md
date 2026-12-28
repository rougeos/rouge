# What the desktop's question is told when memory runs out

When memory runs out the base's guard pauses the person's apps (D173, D197; `os/memory-guard`). It
answers the compositor alone, so the question's program (T2487) is told by the compositor, on its feed
(`src/feed.rs`), and gives its two orders there. This file has the lines; `src/paused.rs` keeps them.

**Who.** The piece whose file says `memory = NAMESPACE`, which needs `feed = yes`. The name is that of the
question's own layer surface. One program can draw other things too, and a press on those is no answer.

**Its surface** stands from the program's start, on the overlay level, with nothing in it, and takes no
pointer and no keyboard until the key comes: starting one then would need the memory that is missing.

- While there is no key it is left out of the picture: it costs a frame nothing.
- While the key is there it is over every other surface, also over one that was shown later. Only the
  locked screen is over it.
- Paused apps get no pointer and no keyboard, so nothing else has to be taken from them for it.

## What it is told

The key `memory` of its state line, whole at each change. There is no such key while nothing is paused.

```json
{"memory":{"enough":true,"others":536870912,"units":[
  {"id":"4711","app":"org.example.Draw","name":"app-org.example.Draw-1.scope","kind":"app","windows":2,"bytes":1073741824}]}}
```

| Key | What it is |
| --- | --- |
| `enough` | `false`: memory is still short and pausing frees no more, so only ending one helps: after "go on" all would be paused again at once. `true` again once an end has made room |
| `units` | The person's own, the largest first, as the guard has them. 512 at most |
| `units[].id` | Text, for the order. It means nothing else |
| `units[].app` | The app's id, or `null` where the unit names none |
| `units[].name` | The unit's name, for one with no app: an environment, a service |
| `units[].kind` | `app`, `container`, `service` or `scope` |
| `units[].windows` | The windows it has here, dialogs not counted |
| `units[].bytes` | Its memory, in whole MiB |
| `units[].ending` | `true` from the order to end it until it is gone. Else there is no such key |
| `others` | What other people's take together. No such key where they have none |

**While the screen is locked** it is `{"memory":{"locked":true}}` and nothing else: no list, no size.

## What it can say

| Line | What it does |
| --- | --- |
| `{"memory":"end","ids":["4711","4712"]}` | Ends those: an app can have several units. What is not saved in them is lost |
| `{"memory":"goOn"}` | All go on. The guard pauses again if memory is still short |

- **Each needs a press of the person's** on the question's surface, a key or a button, once for each press.
- **A press that began less than half a second after the key came** does nothing and is answered with
  nothing: it was meant for what stood there before.
- **None is taken while the screen is locked.**
- One with no press, or that the guard refuses, is answered with `{"memory":"refused"}`. Of one that is
  taken the next state line tells.
