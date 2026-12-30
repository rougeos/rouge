# Typing Chinese and Korean: the design (T1922)

**Status:** proposed by a kit agent on 2026-12-28 and read by the desktop's coordinator, whose points are worked in. Of [the pieces](#13-the-order-of-work) the first two and 2b are built. It follows [the first page](../../../../kit/docs/proposals/typing-chinese-and-korean.md) and the owner's decision, [D263](../../../../decisions/D263-chinese-and-korean-are-typed-with-fcitx5-in-our-look.md).

How sure each claim is: **[M]** tried by us ([section 15](#15-what-was-tried-and-what-was-not)), **[S]** read at the source, **[R]** reported by others, **[J]** my judgment.

## 1. In short

**The owner's condition holds.** Everything fcitx5 and its Korean and Chinese engines can show is either off or handed to us as text to draw [M].

- **For the person:** they add Korean or Chinese in Settings. A letter in the menu bar says which method is on, and Control-Space switches. The list of words stands under the caret, in our look.
- **fcitx5 is asked about one key at a time,** and answers. It draws nothing and has no window, no network and one folder.
- **It is asked only** while a method of its own is on *and* a text field has the keyboard. Never in a password field, at the lock or sign-in, in a game, or for a shortcut.
- **If it hangs or ends,** the keys go straight to the app after a quarter of a second at most, and what was on the screen stays.
- **For everyone else nothing changes:** nothing runs, and apps are offered nothing for it.

The owner has answered the page's two questions ([section 14](#14-for-the-owner)): the Chinese word list is fcitx5's own, and the key marked 한/영 switches too.

## 2. Who talks with whom

```
             text-input-v3                 a line of their own
   the app  <------------->  compositor  <--------------------->  fcitx5
                                 |  ^                              Korean, pinyin,
             words, marked row,  |  |  a press on a row,           zhuyin
             the item's letter   v  |  a page, a method
                         the desktop's program
                       (the list of words, the item)
```

**The two talk on a line of their own.** No other program is on it, and fcitx5 is on no other. The compositor starts fcitx5 itself, as it starts the desktop's pieces, and takes the line only from the process it started. A name is never what decides, and no process number that is looked up later: the kernel says of each connection which process made it, and that has to be the only child of the one that the compositor started. Anybody else's is closed unread.

There are two ways to join them:

| | (a) The Wayland way: `input-method-v2` and `virtual-keyboard` | (b) fcitx5's own interface for apps, on the private line |
| --- | --- | --- |
| A key | fcitx5 gets the whole keyboard. What it does not want comes back as a new key press [S] | The compositor asks about the key. One answer says whether it was taken, and gives the text, in order [M] |
| The key the app gets | Another one, made by fcitx5 | The person's own. Our rules for pasting and for coming to the front count the person's presses ([activation](../activation.md)) |
| A hang | Looks the same as a key that was taken [S] | A question with no answer: known at once [M] |
| The list of words | Needs a second line, to a program that draws panels [M] | Comes on the same line [M] |
| New ways for a program to type into others | Two protocols, to be kept from every other program | None |
| What we write | Both protocols, and the second line | The four answers a message bus gives at a start, about ten calls, and the repeat of a held key that fcitx5 takes |
| If we change to another program than fcitx5 | It may speak the same protocols | We write that part again |

**My pick: (b).** It is the interface that fcitx5's own plugins for GTK and Qt use [S], so it is not a side door. It gives an exact answer to the three hard points: order, a hang, and whose key it is. The compositor then needs neither protocol, and fcitx5 can be built without Wayland, X11 and all of its own drawing [S].

It is how the compositor does it (`src/engine.rs`, `src/engine_line.rs`).

### The line inside the compositor

**What reads it:** a small reader of our own on the socket, and zvariant (MIT) to take a message apart. zvariant is the decoding part of zbus (MIT), which the compositor already has for the login and layout services. zbus's own connection is not used here: it reads on its own, apart from the compositor's loop, and takes a message of up to 128 MiB [S].

**It never waits.** The socket never blocks. In one turn of the loop there is at most one read of a bounded size and one write, as for the desktop's pieces. What is left waits for the next turn.

**When fcitx5 does not take what we send** (its socket is full), that ends like no answer. A question's time runs from the key press and not from the sending, so the keys go to the app after the same 250 ms ([section 9](#9-when-it-hangs-or-ends-in-the-middle-of-a-word)). At most 64 KiB is kept unsent. Past that fcitx5 is ended at once.

**What fcitx5 sends is not trusted.** A length is checked before anything of that length is read [J]:

- a message: 64 KiB;
- a list: ten rows, each of 256 bytes;
- finished or unfinished text: 4,000 bytes, since a message to an app holds 4,096 in all [S];
- all that it says between two keys that it is asked about: 1 MiB. What nobody asked for is read and dropped until then;
- only the few kinds of message that this design uses.

Anything else ends fcitx5, as a crash would. That is judged as a message is read. The compositor looks at an answer's text once more before it is used, wherever it came from.

**Every start has a number,** and an answer or an end says which start it is of. One that belongs to the start before is dropped.

## 3. The methods, and Control-Space

**Who holds the list.** Three ways: fcitx5's own file, the account's file in the base (D421), or the desktop's keyboard file.

My pick is the desktop's, `~/config/desktop/keyboard.json`: the compositor already follows it, and it holds the person's shortcut key. fcitx5 is told its part at each start, so there is one truth.

- **The first method is always the account's own layout.** It is not written a second time. Sign-in and the lock use it.
- **Others follow, layouts and engines in one list:** French, Korean, Pinyin. As `"methods"`: `[{"layout": "fr"}, {"typing": "korean"}]`. What the compositor does not know it passes over, so a file of a later version does no harm. A layout has its variant beside it, where it is one: `{"layout": "ch", "variant": "fr"}` (T2485).
- **Each method has a layout under it.** Korean and zhuyin go by the place of the keys, so they use the American one. Pinyin goes by letters, so it uses the person's own [J].

**Who acts on Control-Space: the compositor,** before any app, where it handles the launcher's key.

- It acts only with two or more methods. With one, Control-Space and the key 한/영 go to the app as today, to a terminal say.
- One press goes to the method used before. Held Control and more presses go on through the list, so three methods are all in reach [J].
- The method is one for the whole desktop, not one a window [J].
- **With Control as the shortcut key** ([D257](../../../../kit/docs/proposals/command-key.md)) it still switches. It is read before shortcuts are translated.
- A switch in the middle of a word finishes the word as it is shown: 한, nihao, 你好 [M]. One that is pressed while a key waits for its answer comes after that key, and before the next one.
- **The key 한/영** goes to the method used before, like one press of Control-Space. It is known by what the layout says of it, so a Korean layout that has it on the right Option key works too.
- **A switch starts nothing.** fcitx5 runs from the time that a method is in the list, on or not ([section 10](#10-what-it-may-do-and-what-it-costs)). From one of its methods to another it goes on too. The first switch to pinyin takes it 22 ms, and later ones under 1 ms [M].
- Apps that use Control-Space themselves lose it, for who has two methods (D263).

**Caps Lock stays as it is.** Korean comes out right with it on [M].

## 4. When it is asked about a key

All of these have to be true:

1. The method that is on is one of fcitx5's.
2. The window with the keyboard has said, by text-input-v3, that a text field is active.
3. The field does not say that it is a password or a PIN, or that its text is hidden.
4. The key is no key of the desktop's own. Those are heard before all of this, and Control-Space is one of them.
5. The key has no Command, Control or Option held. Such a key first finishes the word, as a switch does, and then goes to the app as today. That holds for Option with a letter too: it types what the layout under the method has there, which is nothing for most.

So in a game, a list or a menu no question is asked, and a key costs what it costs today.

| Place | What happens |
| --- | --- |
| The lock | The word is finished as the screen locks. fcitx5 is asked nothing until the unlock |
| Sign-in and first setup | Another compositor, for nobody yet. It never starts fcitx5 |
| The system's question, an administrator's password in it | Refused for that surface as a whole, whatever its field says |
| A field marked as sensitive, but not hidden (a private browser window) | Typing works, and nothing is learned [M] |
| A password asked for in a terminal | Not marked by anyone, so the keys do go through (D263) |
| The launcher and the emoji picker | Fields like any other: a search in Korean works |

**What a key costs** [M], from the question to the answer, on a hosted machine:

| | Half are under | 95 of 100 under | Slowest |
| --- | --- | --- | --- |
| Korean | 0.4 ms | 0.5 ms | 0.9 ms |
| Pinyin | 2.2 ms | 7.9 ms | 9.0 ms |

- Keys and clicks that come while a question is open wait behind it, so nothing overtakes.
- **A key that waited is asked about only in the field it was typed in.** A field that becomes a password's, or is none any more, counts as another one: nothing typed in the one before goes on in it.
- **fcitx5 hears of the keys that it is asked about, and of nothing else.** That a word is over, or that a field is sensitive, it is told with the next of them. So neither a key of a password nor the moment that one was pressed is on the line.
- **A word of pinyin has 50 letters at the most.** A letter more does nothing until some of it is chosen. fcitx5 takes a sentence whole, and what the next letter costs it can grow without end: a sentence of 50 letters took 14 ms a key, the same one 0.8 s at 70 and over 5 s at 86, with more memory than it is allowed [M]. Letters that make no words (angengangeng) get there from 35 on, and that ends as any other hang does.
- **Nothing waits long.** A key that has waited for 250 ms is not asked about any more and goes to the app as it is. So with a method that is slow at every key, the longest wait is about half a second, for the key that locks the screen too.
- A held key that fcitx5 takes, such as Backspace in a word, is repeated by the compositor. One that goes to the app as a key is repeated by the app, as today.

## 5. Which apps this reaches

An app is offered text input **only if the person has added a method of fcitx5's**, and only if it is of a kind that was tried. The way to know the kind is [the emoji picker's](text-insert.md#3-which-apps-are-offered-text-input-and-when-it-is-used), and so is the file that speaks to the app. This is its second user.

| App | Korean and Chinese | How sure |
| --- | --- | --- |
| Ours | Yes: the same. Three gaps in the framework, below | [M] |
| GTK 3, Qt 6 | Yes: Korean, under another desktop | [M] |
| GTK 4 | The same, but the desktop then has to make accents, below | [M] |
| Firefox, Chromium, Electron | Yes: finished and unfinished text from our compositor | [M] |
| Terminals | `foot` yes. Others not tried | [M] |
| Games and other SDL programs | No. SDL 2 says that a text field is active from its start [S], so a game's keys would turn into syllables | [S] |
| X11 apps | No. Each has an X server of its own ([x11-apps](x11-apps.md)), and I saw no way in for this | [J] |
| Qt 5, and what nobody tried | No | [J] |

**What we say where it does not work.** While such an app is in front, the item in the menu bar is dimmed, and the first line of its menu says "*App* can't take Korean". The keys type the layout under the method.

**Used only while a method of fcitx5's is on,** so that typing English is what it is today. GTK 4 is the exception, below.

**The desktop's own surfaces,** the launcher among them, are offered it always. Their programs start before the person's list is read, and hear nothing of it until a method is on.

**An app that was open before.** Most apps learn what a desktop offers only as they start; of those tried only Qt takes it later [M]. So when the first method is added, Settings names the open apps that have to be opened again.

**Accents in GTK 4.** Once GTK 4 is offered text input, it leaves accents and the Compose key to the desktop [M]. So for a person who has added a method, the compositor makes them in those apps, and uses text input there all the time. In [an earlier trial](text-insert.md#10-what-must-be-built-and-what-was-tried) letters sent as keys and accents as text came out in another order when typed all at once. With fcitx5 in the compositor's place, 48 of 48 tries were right, and without it none of 24 [M]. So the compositor sends the letters as text there too. For everyone else GTK 4 keeps doing it itself.

**In our compositor too** [M]. Accents among letters came out right in every app of the table that is offered text input, 40 ms and 5 ms apart, with a method on, with one added and off, and with none added. Offered text input without this, GTK 4 lost all 24.

- **A password in a GTK 4 app** goes the same way, letters and accents. GTK 4 makes no accents there either [M], so a password with one could not be typed. No method is ever asked about it.
- **In every app while a method is on,** the compositor makes them too: a letter that is sent as text never meets the dead key before it.
- A dead key that waits for its letter is not shown. Some apps show it themselves today.
- **A letter that the system has no sequence for** (an acute on a t) keeps its accent as a character of its own, which is what GTK 4 writes by itself [M]. Several dead keys go on one letter, as one character where the system has it in either order (a circumflex and a tilde on an e, for Vietnamese), four at most: a fifth drops the oldest. A digit or a sign comes alone.
  - While a method is on this holds in every app, so Qt 6 and our own field write the accent then, and with it off drop it as they do today.
- **Escape in a sequence** ends it and goes no further, as in GTK 3, GTK 4, Chromium and our own field today [M].
- **A sequence that has begun is the keyboard's, not the method's.** It goes on when the method is late, ends or is switched. A shortcut, a click, another window and the lock end it.
- **Only an app whose windows are GTK 4's** is treated so, and not a browser or a Qt app that has GTK 4 open for its dialogs.
  - Known, and not solved: Electron has nothing of Chromium's open yet as it connects. The newest one tried (46.0.0-beta.8) has GTK 3 [M]. One that came with GTK 4 would be taken for a GTK 4 app.
- **For the pinyin piece:** on the layout "US, international" the apostrophe is a dead key, so xi'an typed there gives á and not the apostrophe that pinyin wants.
- **On a system without such sequences** nobody is offered text input: any app would lose an accent among letters that come as text.
- The sequences are the system's, as at the lock. The person's own file of them (`~/.XCompose`) does not count here, though it does in most apps today.

**The framework's three gaps:**

- Unfinished text is not part of a field's value, so a search as you type is one syllable behind.
- Our password field says that it is no field at all, instead of a password's [M]. It is asked nothing and gets its keys, so nothing goes wrong today.
- Our fields do not send the text around the caret, which this design does not ask for.

## 6. The order of finished text and the next key

A Korean space both finishes the last syllable and is typed itself. In other systems the space has landed *before* the syllable:

- [ibus-hangul 42](https://github.com/libhangul/ibus-hangul/issues/42), open since 2016.
- [Mutter 3090](https://gitlab.gnome.org/GNOME/mutter/-/issues/3090): GTK 3 and GTK 4 apps in GNOME 45, closed in 2024. Qt apps were fine.
- [fcitx5 445](https://github.com/fcitx/fcitx5/issues/445): GTK 4, closed in 2022. It brought the single ordered answer that this design uses.
- [Chromium 407930251](https://issues.chromium.org/issues/407930251) and [Firefox 1772749](https://bugzilla.mozilla.org/show_bug.cgi?id=1772749), the second with fcitx and never confirmed.

There are two places where the order can be lost:

- **Between fcitx5 and us: it cannot be.** One answer holds the text and says that the space was not taken [M].
- **Between us and the app:** the text and the key go to the app in order, but as two kinds of message, and an app may handle them apart.

I typed Korean in three toolkits, 40 ms and 5 ms apart and all at once, 8 times each [M]. The space was handed on in two ways:

| Wrong, of 24 | GTK 3 | GTK 4 | Qt 6 |
| --- | --- | --- | --- |
| Words and spaces, the space as a key | 2 | 0 | 1 |
| Words and spaces, the space as text | 0 | 0 | 0 |
| Words and Return, always a key | 0 of 48 | 0 of 48 | 0 of 48 |

None was wrong at 40 ms. At the other two speeds a space landed one syllable away, as in the reports: `한글을빨 리` for `한글을 빨리`.

**My pick:** while a method of fcitx5's is on in a field, every key that makes a character and was not taken goes to the app as text. Return, Tab, Backspace and the arrows stay keys.

- **What it costs:** an app that waits for the *key* Space or a letter inside a text field does not see it. The maker of ibus-hangul gives this as the reason not to do it [R]. It is only while such a method is on.
- **A held key** sent as text is repeated by the compositor.
- **Return can still be overtaken in principle.** It was not in 144 tries, which is few.

That was with the Wayland way under another desktop. **In our compositor,** with the space as text and Return as a key, 8 times each [M]:

| Wrong, of 8 | GTK 3 | GTK 4 | Qt 6 | Firefox | Chromium | Electron | Ours |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 40 ms and 5 ms apart | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| All at once | 1 | 0 | 8 | 4 | 0 | 0 | 0 |

- What went wrong each time is the Return. In Qt 6 and GTK 3 the text sent *after* it is written before it. In Firefox it is lost, because the next word has begun by the time it is looked at.
- It is in the app: both were sent in order. So it can happen when an app stands still for a moment and a person types Return and the next letter meanwhile.
- **In Firefox it has also happened at a person's pace:** in one of 72 tries 40 ms apart, over five runs, a Return was lost. It is the only miss at that speed in any app.
- **A shortcut in the middle of a word** is a key among texts as Return is. Its order held in all seven 40 ms and 5 ms apart. All at once it was wrong in 8 of 8 in Qt 6 and in about half in Firefox.
- **GTK 4 is not free of it.** All at once, with the check's small method in fcitx5's place, a Return came late there in up to 6 of 8.

**An app that is busy for a moment is enough.** Real fcitx5, Korean typed 40 ms a key, with a Return after a word, while the app stands still for 0.4 s; 8 times each [M]:

| | GTK 3 | GTK 4 | Qt 6 | Firefox | Chromium | Electron | Ours |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Wrong, of 8 | 8 | 8 | 8 | 8 | 0 | 0 | 0 |

In the first three the Returns come after the text that was typed after them, and in Firefox they are lost.

**So what comes next waits until the app has read the key,** 1 s at the most (piece 2b, built). An app does not say when it has dealt with a key, but it answers a ping once it has read what came before. In a trial, three lines typed 40 ms a key while the app stands still, 8 times each [M]:

| Wrong, of 8 | Still for 0.2 s | 0.44 s | 0.9 s |
| --- | --- | --- | --- |
| GTK 3, GTK 4 and Qt 6, each: no wait / up to 250 ms / up to 1 s | 0 / 0 / 0 | 8 / 8 / 0 | 8 / 8 / 0 |
| Firefox | 8 / 0 / 0 | 8 / 8 / 0 | 8 / 8 / 0 |
| Chromium, Electron and ours, each | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

- **All at once,** with no pause: Qt 6 was wrong 8 times, Firefox 6 and GTK 3 twice. With either wait none was, in any of the seven.
- **A person does not feel it** in an app that answers: 40 ms after a Return a key's text is in the app as soon as without it, in the six that are not ours. In ours a letter is on the screen 8 ms after its key with no method on, 12 with one, and 19 right behind a Return [M].
- **An app that never answers** costs the longest wait once. After that nothing waits until it answers again.
- **GTK 4 needs it in English too,** with the method off, once a person has added one: its letters go as text then (section 5). In the other apps nothing waits so with the method off.
- **A person who goes on to something else waits for no app.** A click, Escape, or a key with Command, Control or Option ends the wait at once, and so do another window and the lock. In the seven apps, each standing still, it was over within 1 ms of a click or Escape, and within 11 ms of the others, which were looked at only every 10 ms [M].
- **What that costs:** in an app that stands still just then, it is as without the wait. In GTK 3, GTK 4 and Qt 6 the letter after the Return can land before it, and in Firefox the Return can be lost. So it is after a pause longer than 1 s too. No letter was lost.

## 7. The list of words

**Who draws it.** fcitx5 (not our look), the compositor (it draws no text), or the desktop's program. My pick is the desktop's program, which already draws the menus.

**On what.** A surface of its own that the compositor keeps ready off the screen, shows and places, as it does [the launcher's panel](../../../../kit/docs/proposals/launcher.md). It never takes the keyboard.

**Where it stands**

- **Under the caret,** 4 points below it, at the place the word began. It stays there for the whole word and does not walk with each letter.
- **At the bottom of the screen** it goes above the caret, and stays on that side until the word ends. At the right edge it moves left until it fits. It is always whole on the caret's screen, inside the area windows may use.
- **When the caret moves by itself** (the window is moved, the page scrolls) the list goes with it.
- **When an app does not say where its caret is,** the list stands at the bottom middle of the app's window, with the unfinished text as its first line, since the person may see it nowhere else. Firefox and Chromium say it only once the first unfinished letter is there, within 2 ms of it [M]: the list waits for that before it takes this place.
- What an app says is cut to its own window, so no app can put the list over another.

fcitx5 never learns the place. It has no use for it here.

**The pointer.** A press picks the word. Nothing changes under the pointer, as in our other lists: the one row that is lit is the one Space takes. The list stays while the pointer goes to it. A press anywhere else finishes the word first and then does what it does.

**The keys,** all fcitx5's own [M]: the up and down arrows move the mark, 1 to 9 pick, Space picks the marked one, and going past the last row turns the page, as `=` and Page Down do, and `-` and Page Up back. Return writes the letters as they are. Escape drops the word.

- As fcitx5 is shipped the arrows turn pages. The settings we give it make them move the mark.
- **Up at the first word of all does nothing.** fcitx5 would go to the last page, of characters that nobody knows [M].
- **A sign with more than one form** is written at once: `[` gives 【. fcitx5 asks which of six it is to be, some with an English word beside them [M].

**In step.** fcitx5 sends a list before the answer to the key that changed it, each time (520 keys) [M]. So the compositor takes the list as part of that answer, and it never belongs to another key. Each list has a number, and a press on a row carries it. A press on an old list does nothing, so a wrong word is never picked. A press on the newest is asked as the key of that row's number, which needs no other call.

**When the desktop's program stalls or ends in the middle of a word, typing goes on.** It is on no key's way. fcitx5 holds the list, so Space still picks the marked row and the numbers still pick theirs.

- **It ends:** the list goes, and the menu bar with it. The unfinished text stays in the app, and what is picked is seen there. The program is started again after 0.1 s, as any piece is [S], and is given the list as it is then.
- **It stalls:** an old list is worse than none, since its rows are not the ones the keys pick. The program says which list its picture shows. If that is not the newest for 150 ms, the compositor takes the list off the screen until it is [J].

**The look** is a design round with the owner, which has not been held. What is built takes a menu's parts as they are (`desktop/apps/shell-words`):

- The menu's panel, its rows of 24 points and its highlight. The number stands before the word, in the secondary color.
- One column of up to nine rows. Two small arrows under them, only if there are more pages; the one with no page on its side is faint.
- What is typed so far as a first line, small, only in an app that may not show it.
- No help lines, no emoji among the words (we have the picker), no movement: it is there, and it is gone.

What the round has to settle, each with what is built first:

1. **One column, or one row of words** as a Mac has it, which covers less of the text below.
2. **The size of the characters:** a menu's 13 points, or larger. A character of many strokes is hard to tell from its neighbor at 13.
3. **The marked word:** a menu's gray, or the accent color.
4. **The arrows:** under the words, with no press on them. Or a button for each, or none.
5. **The width:** as wide as the longest word, so it changes with each letter. Or one width while a word lasts.
6. **The numbers:** always there, or only once an arrow key was used.

**fcitx5's own words are never on the list.** I pressed 11 of its shortcuts. As shipped 7 did something: five switched the method and two brought a line of help. With all of them taken off none did [M]. The two lines:

| Its line | In its place |
| --- | --- |
| "[Stroke Filtering]" | Nothing. The feature is off |
| "[Select the word to remove from history]" | A person does need a way to be rid of a wrong word. Settings has "Forget Learned Words…" for all of them, in our words and languages. One word at a time comes later |

Zhuyin has more, when a phrase is added with Control and a number. By rule 5 of section 4 those keys never reach it.

**What a person of a Mac would miss** in this first version:

- opening the list to several columns;
- forgetting a word, or keeping it first, from its row;
- the tabs over pinyin's list;
- how many pages there are.

Each needs an add-on of ours inside fcitx5, which this version does without.

## 8. The item in the menu bar

As [status-items 4.6](../../../../kit/design/status-items.md) has it, and only with more than one method.

- **Its letter:** `US` or `FR` for a layout, `한` for Korean, `拼` for pinyin, `ㄅ` for zhuyin.
- **Its menu:** the methods with a check on the current one. A press on one turns it on. Show Emoji & Symbols comes with the emoji picker, and Keyboard Settings… with its page.
- **It says what the next key will do.** The compositor tells it, since it is the one that decides. Dimmed means: the method is chosen, but the keys now type plain letters. The app takes no text, or the field may want a password.
- Where nothing is being typed, in a window without a field say, it is not dimmed.
- **A switch moves nothing beside it:** one Korean letter has as much room as two Latin ones.

## 9. When it hangs or ends in the middle of a word

**The time: 250 ms without an answer.** The slowest answer measured was 9 ms, for words of a usual length. Pinyin reads its lists as it is switched to, which takes 22 ms, and its first key after that 2 ms [M]. So the first key needs no time of its own.

| Then | |
| --- | --- |
| The unfinished text | Becomes text as it is shown: 한, or `ni hao`. Nothing seen goes away |
| The keys that waited, and the next ones | Go straight to the app, in order, as plain letters |
| The item | Is dimmed |
| fcitx5 | A late answer is dropped, and it forgets the word before the next key. With no answer for 2 s it is ended |
| It is late three times in a row, or sends what can't be used | Ended, as if it had not answered. The key goes to the app. An answer that came in good time counts as such, also when another window had the keyboard by then. So does one that is there when we look, if it was we who stood still |
| Its next start | At once. It was ready again after 51 or 52 ms, in 6 of 6 tries [M]. The next word is typed in the method again |
| If it ends three times in a minute | It is not started again by itself. The menu says "Korean stopped working", with Try Again |

If it ends, its line closes. That was known after 0.7 ms [M], and the same follows without the wait. What it had said before that is read first, and counts.

**If the app itself moves away from the field,** the unfinished text is the app's to keep or drop. When the *person* moves away, by a click or another window, the word is finished first [J].

**One way for all of it** (`typing_word_ends` in `src/typing.rs`). The compositor finishes the word itself, from what is shown, and the method forgets it before its next key. It does so for a shortcut, a click, another window, the lock and a missing answer, so none of them waits for the method.

- As the screen locks, the keys that still wait go to the app first, so none of them lands in the password. What was typed after the key that locks is the password's.
- If the app has left the field when an answer comes, its text goes nowhere, and the key goes to the app as a key.
- A window that comes to the front by itself while a question is open does not wait either. The key in question goes to the window before; what was typed after it goes to the new one, as any key would.
- A key that is held repeats for 10 s at most, as the volume keys do, in case its release never comes.

## 10. What it may do, and what it costs

**When the person is not there**

| | The method that is on | fcitx5 |
| --- | --- | --- |
| The screen locks, or the computer sleeps | Kept. The password is typed in the account's own layout | It saves what it learned, and stays |
| The unlock | It is on again, and the item says so before the first key | Asked again from the first field on |
| Another person comes to the front | Kept, in the session that is left | It saves and is ended, so a person who is away holds none of its memory (10 to 74 MB) |
| The first one comes back | As at an unlock: a desktop that was left is locked ([several people](several-people.md)) | Started as the locked screen comes to the front, so it is ready before the password is typed |
| Sign-out | The next sign-in begins with the account's own layout | It saves and is ended |

Each person has a compositor of their own, and so an fcitx5 of their own.

**Its limits,** put on it before its first line runs, with bubblewrap, the program that already shuts in the reader of pictures:

- no network at all;
- the system's files to read, and one folder to write, for the learned words. Its settings are made new at each start, in memory;
- nothing else of the person's folder, and no other program's sockets or processes;
- the line, and nothing else to speak on;
- one process, which may have threads;
- no system call that no typing method needs: to look into another process, to load a program into the kernel, to keep a key there, to have memory that is not counted, and the like (`src/engine_limits.rs` has the list). Each is refused, not punished, so that a library that only asks goes on;
- 256 MiB of address space, where pinyin has 110 at the most and Korean 17 [M]; 64 MiB for a file, 4 MiB for what it writes in memory, and no core dump.

**Each was tried from inside** (`test/engine-limits-check.py`): a program in fcitx5's place tries every one once, and sees through each wall that is taken out. fcitx5 itself gets ready in the same limits and types Korean. The workflow does that on the machine of its job with the virtual card, where one setting lets a program make such walls. It was tried on x86_64 once too. Where they can't be made, fcitx5 is not started at all.

**Memory** [M]: it runs only for a person who has added a method, 10 MB. Korean adds 1 MB and zhuyin 11 MB. Pinyin adds 43 MB, and only from the first switch to it: until then fcitx5 has the plain letters.

**Nothing typed is written down or shown to anyone who asks.** Not a letter, a word, a row or a learned word, neither by us nor by fcitx5. That holds for each of these:

- a line in any log;
- an answer of the compositor's control socket;
- what inspecting the desktop's program gives, its tree and its pictures. A piece is never started with that on in a session: the compositor hands on a fixed list of variables, and that one is not in it [S];
- the desktop's saved state, or a picture kept of it.

Two places do have the words, because the person wants them there: a screen reader reads the list aloud, and a picture the person takes of the screen shows what is on it.

How it is kept so:

- Its own output is thrown away. Our log has its starts and its ends, and why.
- In a trial its log held nothing of what was typed. With its own tracing on it did, so that is never on [M].
- The words go to the one program that draws them, as events, never as part of the state that is kept. They are in its memory alone, and only while the list is there.
- It leaves no core dump.
- The text around the caret is dropped as it arrives, as for the emoji picker, and never handed on.

**What an app can cost by what it says of its fields** (`src/text_input.rs`):

- **One that never commits** holds a few numbers for each of its text inputs: what it sent last and what it committed last. At most 32 of them count. It can make more, and those are told nothing.
- **One that commits without end** has each commit read as it comes, and nothing follows from it: no answer, no frame, and nobody is woken. The field is looked at when a key needs it.
- **Its words are not kept even until the commit** that would bring them. They are let go as the request that carries them is read.

**What an app sees of it:** that a method is switched on or off. Its text inputs are told `enter` then, or `leave`. A GTK 4 app is told neither, since it is asked for its field all the time.

## 11. The learned words

Pinyin and zhuyin learn what a person picks. Korean learns nothing [S].

- **Where:** one folder for both, `~/config/xdg/data/fcitx5/`, where [the state model](../../../../specs/04-state-model.md) (9.3) puts the data of other makers' parts. It is in the person's own encrypted folder and goes where that goes.
- **When:** fcitx5 saves at its end and every 30 minutes [S], and what it had not saved was lost when it was killed [M]. So we ask it to save a minute after a word, once for all that were chosen in it. That takes it 4 ms [M].
- **At its end:** when nobody needs it any more (the last method is taken away, or another person comes to the front), its line is closed. It saves and ends by itself within 7 ms [M]. One that has not after 1 s is killed. At sign-out it ends with the compositor, so what was learned in the last minute may be lost.
- **Clearing them:** "Forget Learned Words…" in Settings, one button for all engines. The compositor ends fcitx5, removes the folder and starts it: everything was as new [M].
  - It is asked for in the person's file, as the list is (`"isForgettingWords": true` in `keyboard.json`, which Settings writes with `keyboard.settings`), and the compositor takes that out once it is done. So it is not lost with a session that ends meanwhile, and names no folder.
  - One that has not ended after 1 s is killed, and the folder goes then. Until it runs again, what is typed is written as it is.

## 12. The Chinese word list

fcitx5's pinyin has two files: a **word list** (293,000 words) and **statistics** of which word follows which.

**What we know of them**

- Their maker's own statement, added in September 2026 after somebody asked, is LGPL-2.1 or later for both. It names no source [S].
- **The list:** an older open list, open-gram, is in it whole: all 84,053 words of its 2013 release (I compared them). Debian records that one as CC BY-SA 3.0 [S].
- **The statistics:** open-gram's until 2022, the maker's own since [S]. I found nowhere which texts they were counted from.
- **Who ships them today:** Debian in its main archive, and Fedora, both under LGPL [S].
- The earlier claim that it comes from a commercial product was not found at the page cited for it, and is withdrawn ([D263](../../../../decisions/D263-chinese-and-korean-are-typed-with-fcitx5-in-our-look.md)).

**What else there is.** Android's older pinyin keyboard published its list under Apache-2.0: 65,000 rows with how often each is used. How it was collected is not said there either, and nearly all of its longer words are in open-gram's list too.

I built fcitx5's two files from it with fcitx5's own tools. It works [M]:

| | As shipped | From the phone keyboard's list |
| --- | --- | --- |
| Whole sentences right at the first offer, of 40 of my own | 38 | 31 |
| Memory | 76 MB | 38 MB |

**What a person would notice:** more wrong characters in long sentences (酒店 for 九点), so more picking; and newer words missing, 微信 (WeChat) among them. Forty sentences of mine show the direction, not the size. Its statistics know single words only.

## 13. The order of work

| | Piece | Its check | Size |
| --- | --- | --- | --- |
| 0 | The base builds the packages (section 16). It can start now | They run in the test image, and type from a script | large |
| 1 | Text input in the compositor, with a small engine of ours for the test; accents for those who need them | In GTK 3, GTK 4, Qt 6, Firefox, Chromium and our own field: unfinished and finished text, order at three speeds, password fields, accents as before | large |
| 2 | fcitx5 on its line, in its limits | Stopped, killed and sending nonsense in the middle of a word; the limits seen from inside; nothing typed in any log | medium |
| 2b | Text after a Return waits for the app, 1 s at the most, and for none after a click, Escape or a shortcut (section 6) | A trial in the real apps, with the time from a key to its text, with and without; an app that is busy, and one that never answers; each early end | small |
| 3a | The person's list, Control-Space and the key marked 한/영; the system's question is refused as a whole (section 4) | With a choice and with none; keys that wait; a switch between two people; three ends in a minute | medium |
| 3b | The item and its menu (built). Seen by a person: with the list of words, piece 4 | A person's day: apps, lock, a password, a game, two people | small |
| 4a | Pinyin, and its words in the compositor (built) | Words with their keys, at both ends of the list; a word that is too long; a switch between two methods; what it learned is saved; typed with fcitx5 itself, in its limits | medium |
| 4b | The list of words (built, with a menu's look); its design round is still to come | Its place at each edge, on two screens at two scales, with no caret given; an old list pressed; read aloud by the screen reader | large |
| 5 | Settings and first setup | Add, remove, switch, forget learned words. Built: the list and the forgetting, behind `keyboard.settings`. To do: the page | medium |
| 6 | Zhuyin, and Traditional from pinyin | As 4, with these | small |

After piece 3 a person types Korean; after 4 Chinese. Someone who types each every day should try it before it is called done.

**Both outside readers** read pieces 1 and 2 before they merge ([outside reviews](../../../../agents/outside-reviews.md)): the file that speaks to apps, the line and its reader, the start with its limits, and sections 2, 4, 9, 10 and 11 of this page.

## 14. For the owner

Two questions, each with my pick first. **The owner took both picks** (2026-12-28: "Both as you picked"): the list comes with piece 4, the key with piece 3.

**The word list for Chinese**

1. **The one fcitx5 comes with** (my pick). It types clearly better, and Debian and Fedora ship it under the same license statement. The cost: its maker does not say where the words and the statistics come from. That matters because an older open list, open-gram, is in it whole (84,000 of its 293,000 words), and that one is recorded under a share-alike license, which asks that what is made from it is shared on the same terms. It stays a package of its own, so another can take its place.
2. **The phone keyboard's list,** Apache-2.0. The license is plain. More mistakes in long sentences, and newer words missing.

**The key marked 한/영 on Korean keyboards.** You chose Control-Space alone.

1. **It switches too, on keyboards that have it** (my pick). It says so on the key, it does nothing else, and nobody without that key sees a difference. A keyboard that reports it as an ordinary Option key would not get this.
2. **It does nothing,** and Control-Space is the only way.

## 15. What was tried, and what was not

Hosted arm64 machines, Fedora 44's packages, unpacked and not installed. Throwaway scripts on the branch `kit/t1922-trial`, which never lands.

| Run | What | Result |
| --- | --- | --- |
| [52231799852](https://github.com/rougeos/rouge/actions/runs/52231799852) | Everything it can show; Korean, pinyin and zhuyin; memory | 40 points, all as expected |
| [52232240110](https://github.com/rougeos/rouge/actions/runs/52232240110) | The Wayland way, in a terminal | 10, all as expected |
| [52233457884](https://github.com/rougeos/rouge/actions/runs/52233457884) | The private line; hang and end; learned words; the other word list | 20, all as expected |
| [52234058923](https://github.com/rougeos/rouge/actions/runs/52234058923) | Its shortcuts and help lines, on and off | 7, all as expected |
| [52234264034](https://github.com/rougeos/rouge/actions/runs/52234264034) | Its limits | **Did not run:** the hosted machine allows no such limits |
| [52234550195](https://github.com/rougeos/rouge/actions/runs/52234550195) | The order, and accents, in GTK 3, GTK 4 and Qt 6 (the Wayland way) | 504 tries: 3 of 72 wrong with the space as a key, none as text |
| [52236194887](https://github.com/rougeos/rouge/actions/runs/52236194887) | Where the packages' room goes | 834 files, 98.1 MB |
| [52233465823](https://github.com/rougeos/rouge/actions/runs/52233465823) | The same, the first time | **Broke** for the script's own reasons; nothing of it is counted |
| [52239745812](https://github.com/rougeos/rouge/actions/runs/52239745812) | Text put in by our compositor: GTK 3, GTK 4, Qt 6, ours | 45 of 48 points: the Returns of section 6 in GTK 3 and Qt 6, and our password field |
| [52239753527](https://github.com/rougeos/rouge/actions/runs/52239753527) | The same: Electron | 12 of 12. Firefox and Chromium **broke** for the script's own reasons |
| [52241977377](https://github.com/rougeos/rouge/actions/runs/52241977377) | The same: Firefox, Chromium, and ours again | 38 of 39; the one is Firefox's Return |
| [52247789763](https://github.com/rougeos/rouge/actions/runs/52247789763) | No method added: GTK 3, Qt 6, Firefox, SDL 2 | 47 of 55. SDL is offered nothing; the eight only all at once |
| [52247799222](https://github.com/rougeos/rouge/actions/runs/52247799222) | The same: Chromium, Electron, ours, GTK 4 | All of 55. GTK 4 is offered nothing |
| [52248420234](https://github.com/rougeos/rouge/actions/runs/52248420234) | Accents made by our compositor: GTK 3, GTK 4, Qt 6, SDL 2 | 82 of 91; the nine only all at once |
| [52248429415](https://github.com/rougeos/rouge/actions/runs/52248429415) | The same: Firefox, Chromium, Electron, ours | 116 of 120; the four are Firefox's, one of them a Return 40 ms apart |
| [52248439459](https://github.com/rougeos/rouge/actions/runs/52248439459) | GTK 4 offered text input, and nobody making accents | All 24 lost, in a password field too |
| [52249691616](https://github.com/rougeos/rouge/actions/runs/52249691616) | A shortcut in the middle of a word: GTK 3, Qt 6, Firefox | 87 of 96; the nine only all at once |
| [52258492494](https://github.com/rougeos/rouge/actions/runs/52258492494) | All of it again with the last changes: GTK 3, GTK 4, Qt 6, SDL 2 | 90 of 97; the seven only all at once |
| [52258500352](https://github.com/rougeos/rouge/actions/runs/52258500352) | The same: Firefox, Chromium, Electron, ours | 125 of 128; the three are Firefox's, only all at once |
| [52275992088](https://github.com/rougeos/rouge/actions/runs/52275992088) | What a dead key or Compose that comes to nothing gives: GTK 3, GTK 4, Qt 6, Firefox, Chromium, ours | GTK 4 alone keeps the accent on the letter. Ours lost it then, and let Escape through |
| [52281664404](https://github.com/rougeos/rouge/actions/runs/52281664404) | The same after the change, beside GTK 4 by itself: 37 dead keys before a letter, alone and in pairs | 387 of 407 are the same text. In the other 20 no accent of ours is missing: another order, or another character for a rare key |
| [52287117382](https://github.com/rougeos/rouge/actions/runs/52287117382) | All of it on the code of piece 1 as handed in: GTK 3, GTK 4, Qt 6, SDL 2 | 88 of 97; the nine only all at once, one of them Qt 6 with no method added |
| [52287126730](https://github.com/rougeos/rouge/actions/runs/52287126730) | The same: Firefox, Chromium, Electron, ours | 126 of 128; the two are Firefox's Returns, only all at once |
| [52305444077](https://github.com/rougeos/rouge/actions/runs/52305444077) | The memory of each method with one heap: Korean, zhuyin, pinyin | 17, 28 and 110 MiB of address space at the most |
| [52306309927](https://github.com/rougeos/rouge/actions/runs/52306309927) | Korean from fcitx5 by our compositor's own line, without its limits: GTK 3, GTK 4, Qt 6 | 48 of 54: in each the Returns while the app is busy (section 6); the other three only all at once. Ours **did not run** |
| [52306341431](https://github.com/rougeos/rouge/actions/runs/52306341431) | The same: Firefox, Chromium, Electron | 51 of 54; the three are Firefox's, one of them while it is busy, two only all at once |
| [52308882142](https://github.com/rougeos/rouge/actions/runs/52308882142) | The same: ours | 18 of 18 |
| [52309871650](https://github.com/rougeos/rouge/actions/runs/52309871650) | Its limits, on a hosted machine that is no container, with Ubuntu's older fcitx5; the same with a limit taken out, five times | 19 points, all as expected; each of the five seen. A core limit of 0 still starts a program that takes core dumps, and 1 does not |
| [52311111180](https://github.com/rougeos/rouge/actions/runs/52311111180) | The same on x86_64, with a limit taken out twice | 19, all as expected; both seen |
| [52311906852](https://github.com/rougeos/rouge/actions/runs/52311906852) | Text after a Return waits for the app, none, 250 ms or 1 s at the most: GTK 3, GTK 4, Qt 6 | Section 6. With 1 s none is wrong |
| [52311941216](https://github.com/rougeos/rouge/actions/runs/52311941216) | The same: Firefox, Chromium, Electron | The same |
| [52311972220](https://github.com/rougeos/rouge/actions/runs/52311972220) | The same: ours | None is wrong with any of them |
| [52323487853](https://github.com/rougeos/rouge/actions/runs/52323487853) | The wait as it is built: GTK 3, GTK 4, Qt 6 | None of 48 is wrong in each, busy or not, nor of 8 in English in GTK 4 |
| [52323499612](https://github.com/rougeos/rouge/actions/runs/52323499612) | The same: Firefox, Chromium, Electron, ours | None of 48 in each |
| [52326085763](https://github.com/rougeos/rouge/actions/runs/52326085763) | What ends the wait at once: GTK 3, GTK 4, Qt 6 | Each of the five, 5 times of 5. For the other four apps it does not count: the script's click took the field away |
| [52328890857](https://github.com/rougeos/rouge/actions/runs/52328890857) | The same: Firefox, Chromium, Electron, ours | The same, all 5 of 5. In Firefox the Return was lost in most |
| [52349104434](https://github.com/rougeos/rouge/actions/runs/52349104434) | The desktop's own program under our compositor, with a stand-in for fcitx5: the item in the bar, and the time from a letter's key to a picture that has it, in our own app | All 6 points. 8 ms with no method, 12 with one, 19 right behind a Return |
| [52351558881](https://github.com/rougeos/rouge/actions/runs/52351558881) | Pinyin on our own line: what it sends, and in which order | The list always comes before the answer to its key (520 keys). It does not load without `punctuation`. The last part, long words, **broke** for the script's own reasons |
| [52352915383](https://github.com/rougeos/rouge/actions/runs/52352915383) | The same: the keys of the list, long words, the settings by name | Up at the first word goes to the last page. One sentence takes 14 ms a key at 50 letters, 0.8 s at 70, and no answer in 5 s at 86 |
| [52353669075](https://github.com/rougeos/rouge/actions/runs/52353669075) | The same: switches between methods, signs, what it saves and its end | **Broke** for the script's own reasons; nothing of it is counted |
| [52354110416](https://github.com/rougeos/rouge/actions/runs/52354110416) | The same again | The first switch to pinyin takes 22 ms, later ones under 2 ms. Three signs alone ask which form. It saves in 4 ms, and ends by itself 7 ms after its line is closed. The last part, three more sentences, **broke** for the script's own reasons |
| [52354762509](https://github.com/rougeos/rouge/actions/runs/52354762509) | The same: how long a word may be, in eleven kinds | Eight stay under 15 ms a key up to 50 letters. Three that are no words grow slow from 30 to 45 |
| [52355663932](https://github.com/rougeos/rouge/actions/runs/52355663932) | Pinyin in its limits, after Korean and from the same start, on a hosted machine that is no container, with Ubuntu's older fcitx5 | All as expected. 50 letters take 35 ms at the most, and it holds 52 MB of the 256. Without pinyin's package Korean still types |
| [52371472141](https://github.com/rougeos/rouge/actions/runs/52371472141) | The list of words as the desktop's own program draws it, with a stand-in for fcitx5 that offers nine words | All 9 points. The first list of a session is there 0.5 to 0.7 s after its letter, for the program makes its surface then; each later one after 9 to 12 ms, that of a new word too |

**Not tried:** apps of wxWidgets, and GIMP: they have SDL open without drawing with it, so they are taken for SDL's and get no Korean or Chinese; fcitx5 with our compositor as the base will build it (tried with Fedora's and, in its limits, Ubuntu's older one); zhuyin from our compositor, and in its limits; any of this on a real computer; the list with characters in place of the stand-in's letters, by the clock; Cangjie and other table methods; a build of fcitx5 without Wayland and X11; the figures on a slow or full computer.

## 16. For the base's coordinator

**What to build.** Versions and sizes are Fedora 44's aarch64 packages [M].

| Package | Version | Installed | License |
| --- | --- | --- | --- |
| fcitx5 (program, libraries, data) | 5.1.25 | 19.2 MB | LGPL-2.1+ |
| fcitx5-hangul | 5.1.11 | 0.2 MB | LGPL-2.1+, BSD |
| fcitx5-chinese-addons | 5.1.16 | 4.7 MB | LGPL-2.1+ |
| fcitx5-chewing | 5.1.13 | 0.2 MB | LGPL-2.1+ |
| libime, with its word list and statistics | 1.1.18 | 56.6 MB | LGPL-2.1+; parts MIT, BSD |
| libhangul | 0.2.0 | 6.8 MB | LGPL-2.1+ |
| libchewing | 0.13.1 | 7.2 MB | LGPL-2.1+; Rust crates MIT or Apache-2.0, Zlib |
| opencc (Traditional from pinyin) | 1.1.9 | 1.4 MB | Apache-2.0 |
| marisa (opencc needs it) | 0.3.0 | 1.8 MB | BSD-2 or LGPL-2.1+ |

**Size.** The base watches the size of the system's folder; this adds about 70 MB. As Fedora packs it, it is 98 MB, and 29 MB of that nobody would miss [M]:

| Left out first | MB | What a person loses |
| --- | --- | --- |
| Tables of methods we do not offer, Wubi's the largest. Cangjie's is 0.2 MB and can stay | 11.9 | Nothing in this design |
| Names of characters, emoji, spelling, themes | 11.4 | Nothing. Those parts are off |
| Statistics for guessing the next word | 2.6 | Nothing. It is off |
| Tools, icons, translations, documents, files for builders | 3.4 | Nothing. None of it is shown |
| *Then, at a cost:* opencc and marisa | 3.2 | Traditional from pinyin |
| Zhuyin, with its list | 6.3 | Zhuyin |

Half of what stays is one file, pinyin's statistics (34.7 MB). That fcitx5 runs without the first four was not tried. The Chinese and Korean faces are in every image already.

**Needed to build, and not in freedesktop-sdk at our pin** (looked for by name): Boost 1.61 or later (libime links its `iostreams`), `nlohmann_json`, and Corrosion for libchewing's Rust. **There already:** extra-cmake-modules, expat, fmt, gettext, iso-codes, libuuid, libxkbcommon, xkeyboard-config, SQLite, systemd's library, zstd, Rust.

**Left out by build switches** [S], not yet tried:

- fcitx5: `ENABLE_X11`, `ENABLE_WAYLAND`, `ENABLE_ENCHANT`, `ENABLE_XDGAUTOSTART`, `BUILD_SPELL_DICT` and `ENABLE_TEST`, all off. With the first two off it needs no Cairo, Pango or picture library, and the part that draws its own windows is not built.
- fcitx5's add-on for tests, `ENABLE_TESTING_ADDONS`, stays on for the build: fcitx5-hangul and fcitx5-chewing ask for it when they are configured, with their own tests off too. It is built and left out of the image.
- fcitx5-chinese-addons: `ENABLE_GUI`, `ENABLE_BROWSER`, `ENABLE_CLOUDPINYIN`, all off, so no Qt and no curl.
- Not packaged at all: its Lua add-on, its Qt and GTK plugins, its settings program.

**Downloads inside the builds, to pin as sources of their own** [S]: libime's `lm_sc.arpa-20260629`, `dict-20260907` and `table-20240108`; chinese-addons' stroke and reading tables; the Rust crates of libchewing.

**Two licenses to know of** [S]: GPL-2.0 or later stands in test files of fcitx5-hangul and fcitx5-chewing and in one Lua file of the Chinese add-ons, and none of those is in the image. Korean's tables of Chinese characters and of symbols are BSD-3-Clause.

**What it does not bring** [M]: no setuid or setgid file, no system service, nothing on the system bus. Its files for the session bus, its `.desktop` files and its `xinput.d` file are to be left out: only the compositor starts it.
