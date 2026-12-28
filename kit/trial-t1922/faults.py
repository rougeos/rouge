"""A trial, never lands (T1922): each fault put into the source, the step run, its red lines read."""
import subprocess
import sys

TI, TY, ST, TK, AC = "src/text_input.rs", "src/typing.rs", "src/state.rs", "src/toolkit.rs", "src/accents.rs"
EN, EL, LI = "src/engine.rs", "src/engine_line.rs", "src/engine_limits.rs"
WL = "src/word_list.rs"
# Name: what is replaced in which file, and a part of the line it is to turn red.
FAULTS = {
    "before-commit": ([(TI, "        if !is_commit {\n            return;\n        }\n", "")], "a field counts from its commit"),
    "password": ([(TI, "(put.is_typed || !now.kind.is_secret) && ", "")], "a field that becomes a password's"),
    "caret-not-cut": ([(TI, "cut(app_scale::rect_holding(caret, shape::sane_rect(w.geometry()).loc, k), shape::geometry(&w))",
                        "app_scale::rect_holding(caret, shape::sane_rect(w.geometry()).loc, k)")], "a caret outside the window"),
    "goes-unseen": ([("src/state.rs", "        if is_going {\n            self.text_moves();\n        }\n", "")], "as the screen locks"),
    "comes-unseen": ([("src/state.rs", "            crate::behind::keep_more(&self.dh, f);\n            self.text_moves();\n", "            crate::behind::keep_more(&self.dh, f);\n")], "another window of the app"),
    "counts-asked-only": ([(TI, "        if is_commit {\n", "        if is_commit && self.is_asked {\n")], "its commits were counted"),
    "zero-byte": ([(TI, " && !t.contains('\\0')", "")], "Traceback|what the protocol can't carry"),
    "later-untold": ([(TI, "            input.enter(surface);\n        }\n    }\n}\n\nimpl Dispatch2<ZwpTextInputV3", "        }\n    }\n}\n\nimpl Dispatch2<ZwpTextInputV3")],
                     "one that it makes while it has the keyboard"),
    "no-bound": ([(TI, "PER_CLIENT: usize = 32", "PER_CLIENT: usize = 64")], "text inputs of an app"),
    "keeps-text": ([(TI, "    sent: Sent,\n    field: Option<Kept>,", "    sent: Sent,\n    heap: Vec<String>,\n    field: Option<Kept>,"),
                    (TI, "            _ => {}\n        }\n        if !is_commit", "            input::Request::SetSurroundingText { text, .. } => self.heap.push(text),\n            _ => {}\n        }\n        if !is_commit")],
                   "never committed (20 MB)"),
    # pinyin.py
    "words-stay": ([(TY, "        self.words = Words::default();\n        match &mut self.asked_of", "        match &mut self.asked_of")], "a shortcut finishes it as it is shown"),
    "words-of-before": ([(EL, "        if is_panel && self.open.is_some()", "        if is_panel && false && self.open.is_some()")], "each key has its words"),
    "up-to-the-last": ([(TY, "(is_first && key.sym == Keysym::Up) || ", "let _ = is_first;\n    ")], "Up at the first of all"),
    "no-longest": ([(TY, ">= LETTERS_MAX)", ">= 60)")], "a word has 50 letters at the most"),
    "sign-asks": ([(TY, "            if !answer.unfinished.is_empty() && !answer", "            if false && !answer")], "a sign with more than one form"),
    "sign-twice": ([(TY, "                answer.marked = None;\n                self.typing.forgets();\n", "                answer.marked = None;\n")], "a sign with more than one form"),
    "turn-starts": ([(TY, "        let does = engine.turns(name).is_ok();\n", "        let does = engine.turns(name).is_ok() && false;\n")], "a switch between two methods"),
    "turn-untold": ([(TY, "        let does = engine.turns(name).is_ok();\n", "        let _ = (engine, name);\n        let does = true;\n")], "a switch between two methods"),
    "turn-before-the-end": ([(EL, "                self.is_told_over(&field)?;\n                self.turns", "                let _ = &field;\n                self.turns")], "it hears of the word's end first"),
    "never-saves": ([(TY, "                self.typing_saves_soon();\n", "")], "what it learned is written down"),
    "saves-each": ([(TY, "        if self.typing.saves.is_some() {\n            return;\n        }\n", "")], "what it learned is written down"),
    "killed-at-once": ([(EN, "(self.is_leaving, self.then) = (true, then);", "(self.is_leaving, self.then) = (false, then);")], "it ends by itself"),
    "never-killed": ([(EN, "                    let _ = child.kill();\n                }\n                let _ = child.wait();", "                }\n                let _ = child.wait();")], "one that does not is ended"),
    # switching.py, what Settings asks
    "un-stays": ([(EN, "        match std::fs::remove_dir_all(&words) {", "        match std::fs::read_dir(&words).map(drop) {")], "asked to forget, it ends"),
    "un-all": ([(EN, "    let words = data()?.join(WORDS);\n", "    let words = data()?;\n")], "its folder is emptied and no other"),
    "un-starts-early": ([(TY, "        self.typing.is_unlearning = true;\n", "")], "asked to forget"),
    "un-asks-on": ([("src/shortcut_key.rs", "    if said.remove(FORGETTING).is_none() {", "    if said.remove(FORGETTING).is_some() {")], "asked to forget, it ends"),
    "un-never-killed": ([(EN, "                    let _ = child.kill();\n                }\n                let _ = child.wait();", "                }\n                let _ = child.wait();")], "one that does not end by itself is ended"),
    "un-off-after": ([(TY, "                state.typing.is_unlearning = false;\n                state.typing_runs();", "                state.typing.is_unlearning = false;\n                state.typing.on = None;\n                state.typing_runs();")], "with the same method"),
    "un-only-running": ([(TY, "            (_, Some(then)) => engine::on_its_thread(then),\n", "")], "with no method in the list what was learned"),
    "list-emptied": ([(TY, "s.as_array().map(Vec::as_slice))?;", "s.as_array().map(Vec::as_slice)).unwrap_or(&[]);")], "a list that can't be read"),
    # word_list.py
    # (Either of the two is enough.)
    "wl-password": ([(TY, "(!field.kind.is_secret && !self.question_has_keyboard())", "(!self.question_has_keyboard())"), (TY, "self.text_field().filter(|f| f.number == self.typing.field)?", "self.text_field()?")], "it goes as the field becomes a password's"),
    "wl-locked": ([(WL, "        let place = self.typing_offers().and_then(|_| self.text_place());\n", "        if self.lock.is_shut() {\n            return;\n        }\n        let place = self.typing_offers().and_then(|_| self.text_place());\n")], "it is never on the locked screen"),
    "wl-not-drawn": ([(WL, "        } else if is_drawn {\n            self.kept_show", "        } else {\n            self.kept_show")], "nothing said drawn it is not seen"),
    "wl-old-stays": ([(WL, "OLD: Duration = Duration::from_millis(150)", "OLD: Duration = Duration::from_millis(1500)")], "an old list goes after a while"),
    "wl-walks": ([(WL, "list.caret.filter(|_| !list.is_first)", "list.caret.filter(|_| false)")], "it stays where the word began"),
    "wl-shadow": ([(WL, "    taken.and_then(|r| r.intersection(whole)).filter(|r| !r.is_empty()).unwrap_or(whole)", "    let _ = taken;\n    whole")], "with a shadow around it"),
    "wl-any-press": ([(WL, " && std::mem::take(&mut list.is_pressed) {", " {")], "a choice with no press on the list"),
    "wl-any-list": ([(WL, "n == list.kept.number() && ", "n > 0 && ")], "a word of an older list"),
    "wl-press-ends": ([(ST, "            if !is_on_words {\n                self.typing_breaks_off();", "            if true {\n                self.typing_breaks_off();")], "a press on it ends neither"),
    "wl-told-to-all": ([("src/feed.rs", "        if words {\n            v[\"words\"]", "        if words || true {\n            v[\"words\"]")], "and no other piece is"),
    "wl-keyboard": ([("src/kept.rs", "current().keyboard_interactivity = KeyboardInteractivity::None", "current().keyboard_interactivity = KeyboardInteractivity::Exclusive")], "the keyboard stays with the app"),
    "wl-no-text": ([(WL, "text: caret.is_none().then(", "text: false.then(")], "with no caret it is told"),
    "wl-no-room": ([(WL, "(was_above || below.saturating_add(size.h) > end.y)", "was_above")], "with no room below it stands above"),
    "wl-died": ([("src/kept.rs", "(kept.surface, kept.said, kept.drawn) = (None, 0, 0);", "kept.surface = None;")], "is not seen before it is said drawn"),
    # typing.py
    "keys-overtake": ([(ST, "        if self.typing.waits(crate::typing::Waiting::Key(code, state, time, field, std::time::Instant::now())) {\n", "        if false {\n")], "are done after it, in order"),
    "click-overtakes": ([(ST, "        if self.typing.waits(crate::typing::Waiting::Button(button, state, time)) {\n", "        if false {\n")], "are done after it, in order"),
    "pointer-overtakes": ([(ST, "        if self.typing.waits(crate::typing::Waiting::Pointer(pos, time)) {\n", "        if false {\n")], "and the click where the pointer was"),
    "space-as-key": ([(TY, "        let letter = key.filter(|_| !is_taken).and_then(|k| k.letter());\n", "        let letter: Option<char> = None;\n")], "is text too"),
    "release-goes-on": ([(ST, "        Some(KeyFate::System(_) | KeyFate::Typed) => (true,", "        Some(KeyFate::Typed) => (false, repeating == Some(code)),\n        Some(KeyFate::System(_)) => (true,")], "letters it takes are unfinished text"),
    "shortcut-in-word": ([(ST, "                if modifier == Some(false) {\n                    data.typing_breaks_off();\n                }\n", "")], "a shortcut finishes the word"),
    "click-in-word": ([(ST, "            self.glide_end();\n            self.typing_breaks_off();\n", "            self.glide_end();\n")], "so does a press of the pointer"),
    "window-in-word": ([(ST, "            self.typing_breaks_off();\n        }\n        let is_going", "        }\n        let is_going")], "and another window"),
    "password-asks": ([(TY, "(self.typing.is_on && !field.kind.is_secret)", "self.typing.is_on")], "in a password's, the keys are the app's"),
    "word-of-another-field": ([(TY, "            self.typing.forgets();\n            self.typing.accents.forgets();\n            self.typing.field = field;\n", "            self.typing.accents.forgets();\n            self.typing.field = field;\n")], "in a field enabled anew"),
    "no-repeat": ([(ST, "            self.key_repeat_start(code, Repeats::Typed(key));\n", "")], "a letter that is held"),
    "repeats-on": ([(ST, "        Some(KeyFate::System(_) | KeyFate::Typed) => (true, repeating == Some(code)),", "        Some(KeyFate::Typed) => (true, false),\n        Some(KeyFate::System(_)) => (true, repeating == Some(code)),"),
                    (ST, "                || !matches!(state.key_fates.get(&code), Some(KeyFate::System(_) | KeyFate::Typed))\n", "")], "a letter that is held"),
    "no-deadline": ([(TY, "ANSWERS_WITHIN: Duration = Duration::from_millis(250)", "ANSWERS_WITHIN: Duration = Duration::from_millis(1900)")], "with no answer the word stays"),
    "s1": ([(TY, "    fn typing_word_ends(&mut self) {\n", "    fn typing_word_ends(&mut self) {\n        self.typing.accents.forgets();\n")], "takes nothing from it|nor does the end of the time"),
    "s2": ([(TI, "if !self.text.on.as_ref().is_some_and(|(s, _)| toolkit::leaves_accents(s)) {", "if true {")], "its field and a sequence go on"),
    "s3": ([(TY, "if made != Made::Nothing {", "if made == Made::Part {")], "so is one that is held and ends"),
    "s4": ([(TY, "self.is_added && self.accents.is_there()", "self.is_added")], "where the system has no sequences"),
    "s5": ([(TK, "self.takes_text() && self.toolkit() == Toolkit::Gtk4 && !self.qt_wayland && !self.ours", "self.gtk4")], "a browser that has GTK 4"),
    "s6": ([(TY, "if self.typing.is_overdue { self.typing.lates + 1 }", "if self.typing.question.is_none() { self.typing.lates + 1 }")], "three answers in good time"),
    "still-asked": ([(TY, "        self.typing.owes |= key.is_some();\n", "")], "so do the next ones|with no answer"),
    "never-ended": ([(TY, "            state.typing_ended(\"it did not answer\");\n", "")], "after 2 s it is started again"),
    "late-answer": ([(TY, "            // It came too late, or the keyboard had gone elsewhere. The method was told to forget that word.\n", "            let put = Put { finished: &answer.finished, unfinished: &answer.unfinished, marked: answer.marked.clone(), is_typed: false };\n            self.typing_writes(put, None, false);\n")], "an answer that comes too late"),
    "word-not-forgotten": ([(TY, "        self.typing.forgets();\n        self.typing_writes(Put { finished: &shown,", "        self.typing_writes(Put { finished: &shown,")], "an answer that comes too late|a shortcut|lock"),
    "ends-for-ever": ([(TY, "ENDS: usize = 3", "ENDS: usize = 99")], "the third end within a minute"),
    # text_offer.py
    "offered-to-all": ([("src/globals.rs", "client.get_data::<ClientState>().is_some_and(|c| c.takes_text)", "client.get_data::<ClientState>().is_some()")], "nobody has added a method"),
    "sdl-offered": ([(TK, "is_tried && !self.own_drawing", "is_tried")], "libSDL3.so.0') is not offered"),
    "waits-for-ever": ([(TK, "                    state.comes_unread(n);\n                    TimeoutAction::Drop\n", "                    let _ = (n, state);\n                    TimeoutAction::Drop\n")], "is let in without it"),
    "read-in-the-loop": ([(TK, "        let key = crate::clients::key_of(&data);\n        match", "        let key = crate::clients::key_of(&data);\n        std::thread::sleep(self.toolkits.slow);\n        match")], "and nobody waits for it"),
    "late-counts": ([(TK, "            && let Some(coming) = coming.take()\n        {\n", "            && let Some(mut coming) = coming.take()\n        {\n            coming.1.takes_text = true;\n")], "is let in without it"),
    # 1d, in typing.py
    "accents-unmade": ([("src/accents.rs", "        let Some(state) = &mut self.state else { return Made::Nothing };\n        let is_open", "        return Made::Nothing;\n        #[allow(unreachable_code)]\n        let Some(state) = &mut self.state else { return Made::Nothing };\n        let is_open")], "an accent is text, after the word"),
    "backspace-breaks": ([("src/accents.rs", "matches!(sym, Keysym::BackSpace | Keysym::Escape)", "matches!(sym, Keysym::Escape)")], "takes back the dead key alone"),
    "sequence-goes-on": ([(TY, "        self.typing.accents.forgets();\n        self.typing_word_ends();", "        self.typing_word_ends();")], "a shortcut ends a sequence"),
    "dead-key-repeats": ([(TY, "if made != Made::Nothing {", "if matches!(made, Made::Text(_)) {")], "a dead key that is held is one"),
    "accent-dropped": ([(AC, "(!accents.is_empty()).then(", "(!accents.is_empty() && dead.is_empty()).then(")], "a letter that no sequence has|and those that no sequence has"),
    # engine.py, piece 2
    "any-process": ([(EN, "if is_ours(&stream, pid)\n", "if (true || is_ours(&stream, pid))\n")], "three others that connect before it"),
    "socket-stays": ([(EN, "if self.conns.len() == Line::CONNECTIONS\n", "if self.conns.len() > Line::CONNECTIONS\n")], "the socket is gone once both|a third connection is refused"),
    "never-ready": ([(EN, "READY_WITHIN: Duration = Duration::from_secs(5)", "READY_WITHIN: Duration = Duration::from_secs(50)")], "one that does not get ready"),
    "environment": ([(EN, "cmd.env_clear().stdin(", "cmd.stdin(")], "it gets nothing of the session's environment"),
    "no-place": ([(EN, "                libc::write(place, ENDS_EARLY.as_ptr().cast(), ENDS_EARLY.count_bytes());\n", "                let _ = (place, ENDS_EARLY);\n")], "it gets nothing of the session's environment"),
    "no-limits": ([(EN, "                engine_limits::limits()\n", "                Ok(())\n")], "it has its limits"),
    "words-open": ([(EN, 'let words = record::private(&data, "fcitx5", person).map_err(std::io::Error::other)?;', 'let words = data.join("fcitx5"); std::fs::create_dir_all(&words)?;')], "the one folder that it can write to"),
    "not-killed": ([(EN, "            let _ = child.kill();\n", "")], "stopped in the middle of a word"),
    "end-unheard": ([(EN, "        if self.typing.engine(number).is_some() {\n            self.typing_ended(why);\n", "        if false {\n            self.typing_ended(why);\n")], "killed, its word is finished within"),
    "speaks-aloud": ([(EN, ".stderr(Stdio::null())", "")], "nothing of what it sent"),
    "noise-for-ever": ([(EL, "UNASKED_MAX: usize = 1 << 20", "UNASKED_MAX: usize = 1 << 40")], "one that writes without end"),
    "text-too-long": ([(EL, "TEXT_MAX: usize = 4000", "TEXT_MAX: usize = 40000"), (TY, "text.len() + char::MAX.len_utf8() <= TEXT_MAX", "text.len() < TEXT_MAX * 10"), (TI, "t.len() <= TEXT_MAX && ", "")], "a text that is too long"),
    "answer-dropped": ([(EN, "        for told in told {\n", "        for told in told.into_iter().filter(|_| heard.is_ok()) {\n")], "with bytes that are nothing right after it counts"),
    "repeat-stays": ([(ST, "            self.key_repeat_start(code, Repeats::Typed(key));\n            self.typing_key(field, key);\n", "            self.typing_key(field, key);\n            self.key_repeat_start(code, Repeats::Typed(key));\n"),
                     (ST, "                || !matches!(state.key_fates.get(&code), Some(KeyFate::System(_) | KeyFate::Typed))\n", "")], "one that can't be asked any more"),
    "wait-none": ([(TY, "if self.typing.is_leaving || !self.typing.is_added {", "if true {")], "a letter after a Return waits until"),
    "wait-counts-as-method": ([(TY, "self.typing.read_at.map_or(since, |t| t.max(since))", "self.typing.read_at.map_or(since, |_| since)")], "a letter after a Return waits until"),
    "wait-each-time": ([(TY, "                    ping.is_missed = true;\n", "                    let _ = ping;\n")], "one that stands still costs"),
    "wait-never-again": ([(ST, "        p.is_missed = false;\n", "")], "one that stands still costs"),
    "wait-click": ([(TY, "        self.is_leaving |= matches!(what, Waiting::Button(_, ButtonState::Pressed, _));\n", "")], "a way out of it ends that at once"),
    "wait-keys": ([(ST, "state == smithay::backend::input::KeyState::Pressed && self.is_way_out(code);", "state == smithay::backend::input::KeyState::Pressed && self.is_way_out(code) && false;")], "a way out of it ends that at once"),
    "wait-held": ([(ST, " || keys.iter().any(|held| leads(*held))", "")], "a way out of it ends that at once"),
    "wait-let-go": ([(ST, "        keys.retain(|held| !self.typing.lets_go(*held));\n", "        keys.retain(|held| !self.typing.lets_go(*held) || true);\n")], "a letter typed after Control was let go"),
    "wait-leaving-stays": ([(TY, "        self.typing.is_leaving &= !self.typing.waiting.is_empty();\n", "")], "a way out of it ends that at once"),
    "wait-asked-once": ([(TY, "if std::mem::take(&mut reader.is_again)\n", "if std::mem::take(&mut reader.is_again) && false\n")], "one that owes an answer"),
    "wait-elsewhere": ([(TY, "        self.typing_word_ends();\n        self.typing_reads_no_more();\n", "        self.typing_word_ends();\n")], "another window that has the keyboard|Traceback"),
    # (Without the lock's way through it, which would go round for ever.)
    "wait-other-window": ([(TY, "        self.typing_word_ends();\n        self.typing_reads_no_more();\n", "        self.typing_word_ends();\n"),
                           (TY, "        self.typing_breaks_off();\n        while !self.typing.waiting.is_empty() {\n            self.typing_goes_on();\n            self.typing_breaks_off();\n",
                            "        self.typing_breaks_off();\n        self.typing_reads_no_more();\n        while !self.typing.waiting.is_empty() {\n            self.typing_goes_on();\n            self.typing_breaks_off();\n            self.typing_reads_no_more();\n")], "another window that has the keyboard"),
    "wait-with-none": ([(TY, "if self.typing.is_leaving || !self.typing.is_added {", "if self.typing.is_leaving {")], "there a letter after a Return waits with no method on too"),
    "wait-for-all": ([(ST, "modifier == Some(false) && field.is_some() {\n            self.typing_app_reads", "modifier == Some(false) {\n            self.typing_app_reads")], "with no method on nothing does"),
    "switch-no-choice": ([(ST, "crate::typing::switch_of(first, held).filter(|_| data.typing.has_choice())", "crate::typing::switch_of(first, held)")], "with no list Control-Space"),
    "switch-stays-in-front": ([(TY, "{ self.lock.is_in_front() && !self.typing.is_given_up }", "{ !self.typing.is_given_up }")], "as another session comes to the front it is ended"),
    "switch-not-told-of-front": ([("src/lock.rs", "            self.feed_area();\n            self.typing_runs();\n", "            self.feed_area();\n")], "as another session comes to the front it is ended"),
    "switch-asks-when-off": ([(TY, "let may_ask = self.typing.is_on() && ", "let may_ask = ")], "in a GTK 4 app nothing is asked with the method off"),
    "switch-choosing-stays": ([(ST, "        self.typing.is_choosing &= held.ctrl;\n", "")], "with two methods a press goes back"),
    "switch-other-not-started": ([(TY, "if !is_wanted || self.typing.on.is_some_and(|on| self.typing.is_for != Some(on)) {", "if !is_wanted {")], "the one switched to is the one that is asked"),
    "switch-never-back": ([(TY, "    if !on_and_on && before != on && is_there(before) {\n        return before;\n    }\n", "")], "with two methods a press goes back"),
    "item-any-method": ([(TY, "if to.is_some_and(|to| !typing.methods.contains(&to)) || !typing.has_choice() || self.lock.is_shut() {", "if !typing.has_choice() || self.lock.is_shut() {")], "the bar is told the list"),
    "item-behind-the-lock": ([(TY, "|| !typing.has_choice() || self.lock.is_shut() {", "|| !typing.has_choice() {")], "behind the lock nothing is chosen"),
    "item-never-plain": ([(TY, "\"plain\": self.typing_plain()", "\"plain\": null")], "it is told why"),
    "item-not-told-again": ([(TY, "        if told != self.typing.told {\n            self.typing.told = told;\n            self.feed_update();\n        }\n", "        self.typing.told = told;\n")], "the bar is told the list|it is told why"),
    "item-for-everyone": ([(TY, "        if !typing.has_choice() {\n            return None;\n        }\n", "")], "the bar is told of none"),
    "switch-starts-anew": ([(TY, "        typing.is_given_up = false;\n        self.typing_is(to);\n", "        typing.is_given_up = false;\n        self.typing_turns(to);\n")], "no switch starts it anew"),
    "switch-gives-up-never": ([(TY, "            self.typing.is_given_up = true;\n", "")], "after three ends in a minute|Traceback"),
    "switch-gives-up-for-good": ([(TY, "        typing.is_given_up = false;\n        self.typing_is(to);\n", "        self.typing_is(to);\n")], "after three ends in a minute"),
    "switch-question": ([(TY, "self.text_field().filter(|_| !self.question_has_keyboard())?", "self.text_field()?")], "asked nothing in the system's question"),
    "switch-pieces-late": ([("src/shell.rs", "takes_text: state.typing.is_offered_to_pieces(),", "takes_text: state.typing.is_offered(),")], "types in a field of the desktop's own too|Traceback"),
    "switch-list-stays": ([(TY, "        self.typing.is_given_up = false;\n        let on = self.typing.on.filter(|on| methods.contains(on));\n", "        if methods.is_empty() {\n            return;\n        }\n        let on = self.typing.on.filter(|on| methods.contains(on));\n")], "with the method taken out of the list"),
    "switch-any-modifier": ([(TY, "if held.ctrl && !(held.alt || held.logo || held.shift) => Some(true)", "if held.ctrl => Some(true)")], "with Shift held it is the app's"),
    "switch-word-lost": ([(TY, "    fn typing_is(&mut self, on: Option<Method>) {\n        self.typing_word_ends();\n", "    fn typing_is(&mut self, on: Option<Method>) {\n        self.typing.shown.clear();\n        self.typing.forgets();\n")], "with the word finished as it is shown"),
    "end-overtakes": ([(EN, "            while self.engine_hears(number, conn) == Found::Something {}\n", "            let _ = conn;\n")], "with its end right after it counts"),
    "key-lost": ([(TY, "} else { is_taken && is_there() };", "} else { let _ = is_there; is_taken };")], "a key that it takes and writes nothing for"),
    "slow-start-ended": ([(TY, "if state.typing.is_starting() {", "if false {")], "a slow start goes on all the same"),
    "asks-who-is-there": ([(EN, "        let _ = std::fs::remove_file(&path);\n", "        if UnixStream::connect(&path).is_ok() { return Err(std::io::Error::other(\"taken\")); }\n        let _ = std::fs::remove_file(&path);\n")], "what is in its socket's place|Traceback"),
    "accepts-without-end": ([(EN, "                Err(_) => return Ok(PostAction::Remove),\n", "                Err(_) => {}\n")], "with no descriptor left"),
    "any-answer": ([(EL, "self.open.take_if(|(call, _)| *call == to)", "self.open.take()")], "answers a question that was not asked"),
    "sensitive-untold": ([(EL, "if question.is_sensitive != self.is_sensitive {", "if false {")], "of a sensitive field it is told"),
    "over-untold": ([(EL, "if std::mem::replace(&mut self.is_over, question.is_over) {", "if std::mem::replace(&mut self.is_over, question.is_over) && false {")], "of keys in a password|which is dropped then"),
    "over-at-once": ([(EL, "        self.is_over = true;\n        if let", '        self.is_over = true;\n        if let At::Ready(field) = &self.at { let field = field.clone(); let _ = self.calls(&field, CONTEXT, "Reset", &(), false); }\n        if let'),
                      (EN, "        self.line.forgets();\n", "        self.line.forgets();\n        let _ = self.writes();\n")], "of keys in a password"),
    "password-one-look": ([(TY, "kind.is_some_and(|k| !k.is_secret)", "kind.is_some()")], "of keys in a password, in an app that leaves its accents to us"),
    "password-no-look": ([(TY, "kind.is_some_and(|k| !k.is_secret)", "kind.is_some()"), (TY, "(self.typing.is_on() && !field.kind.is_secret)", "self.typing.is_on()")], "of keys in a password, in any other"),
    # engine-limits-check.py
    "room-unbounded": ([(LI, 'add(&["--size", ROOM, "--perms"', 'add(&["--perms"')], "its room has an end"),
    "file-unbounded": ([(LI, "(libc::RLIMIT_FSIZE, FILE), ", "")], "so has a file"),
    "memory-unbounded": ([(LI, "(libc::RLIMIT_AS, MEMORY), ", "")], "and its memory"),
    "core": ([(LI, "(libc::RLIMIT_CORE, CORE), ", "")], "it leaves no core"),
    "files-seen": ([(LI, '"--ro-bind", "/usr", "/usr", ', '"--ro-bind", "/usr", "/usr", "--ro-bind", "/tmp", "/tmp", ')], "a file of the person's"),
    "processes": ([(LI, "step(ANY_BIT, libc::CLONE_THREAD as u32, 1, 0)", "step(ANY_BIT, libc::CLONE_THREAD as u32, 1, 1)")], "it can start a thread and no process"),
    "memory-uncounted": ([(LI, "    libc::SYS_memfd_create, libc::SYS_shmget, libc::SYS_msgget, libc::SYS_semget,\n", ""), (LI, "REFUSED: [i64; 16]", "REFUSED: [i64; 12]")], "nor the calls that no method needs"),
    "session-seen": ([(LI, '"--clearenv", ', ""), (EN, "cmd.env_clear().stdin(", "cmd.stdin(")], "and its environment is ours"),
    "outlives": ([(LI, '"--disable-userns", "--die-with-parent", "--new-session"]);', '"--disable-userns", "--new-session"]);')], "with the compositor killed"),
    "dead-to-app": ([(AC, "if is_dead(sym) || (is_open && sym == Keysym::Multi_key) {", "if is_dead(sym) && !is_open {")], "a dead key after a dead key"),
    "digit-with-accent": ([(AC, ".filter(|c| c.is_alphabetic())?", ".filter(|c| !c.is_control())?")], "a character that is no letter"),
    "escape-goes-on": ([(AC, "matches!(sym, Keysym::BackSpace | Keysym::Escape)", "matches!(sym, Keysym::BackSpace)")], "Escape ends a sequence"),
    "release-alone": ([(ST, "        Some(KeyFate::System(_) | KeyFate::Typed) => (true, repeating == Some(code)),", "        Some(KeyFate::Typed) => (false, repeating == Some(code)),\n        Some(KeyFate::System(_)) => (true, repeating == Some(code)),")], "Escape ends a sequence"),
    "one-order": ([(AC, "for keys in [last, &turned[..]] {", "let _ = &turned;\n            for keys in [last] {")], "two of them are one character"),
    "all-of-them": ([(AC, "BEFORE: usize = 3", "BEFORE: usize = 99")], "of six the last four"),
    "before-stays": ([(AC, "        self.before.clear();\n", "")], "another window and the lock"),
    "outlives-both": ([(TY, "        self.typing.accents.forgets();\n        self.typing_word_ends();", "        self.typing_word_ends();"), (TY, "            self.typing.accents.forgets();\n            self.typing.field = field;", "            self.typing.field = field;")], "another window and the lock"),
    "gtk4-not-asked": ([(TI, "self.text.asks || toolkit::leaves_accents(s)", "self.text.asks")], "a GTK 4 app has its accents from here"),
    "gtk4-password-left": ([(TY, "(field.leaves_accents || (self.typing.is_on && !field.kind.is_secret))", "(!field.kind.is_secret && (field.leaves_accents || self.typing.is_on))")], "in its password's field too"),
    "gtk4-password-asks": ([(TY, "!self.typing.is_behind && !is_secret", "!self.typing.is_behind && (!is_secret || true)")], "in its password's field too"),
}


def run(step):
    r = subprocess.run([sys.executable, "-I", *(["test/engine-limits-check.py"] if step == "limits" else ["test/headless-check.py", "--renderer", "pixman", "--only", step]), "--target", "target/checked"],
                       capture_output=True, text=True)
    lines = (r.stdout + r.stderr).splitlines()
    return r.returncode, [l for l in lines if l.startswith(("PASS pixman", "PASS engine"))], [l for l in lines if l.startswith(("FAIL ", "Traceback"))], lines


step, names = sys.argv[1], sys.argv[2:]
code, passed, failed, lines = run(step)
print(f"== clean: exit {code}, {len(passed)} passed, {len(failed)} failed", flush=True)
if code or not passed:
    print("\n".join(lines[-40:]))
    sys.exit("BROKEN: red with the clean build")
seen = 0
for name in names:
    edits, line = FAULTS[name]
    before = {}
    for path, old, new in edits:
        text = open(path).read()
        before.setdefault(path, text)
        assert text.count(old) == 1, (name, path, text.count(old))
        open(path, "w").write(text.replace(old, new))
    try:
        b = subprocess.run(["cargo", "build", "--locked", "--profile", "checked", "--features", "scanout-check" if step == "limits" else "test-hooks", "--bins"], capture_output=True, text=True)
        if b.returncode:
            print(f"== {name}: DOES NOT BUILD\n{b.stderr[-1500:]}", flush=True)
            continue
        code, passed, failed, lines = run(step)
        hit = [l for l in failed if any(p in l for p in line.split("|"))]
        seen += bool(hit)
        print(f"== {name}: exit {code}, {'SEEN' if hit else 'NOT SEEN'}: {len(failed)} red", flush=True)
        print("\n".join("   " + l[:400] for l in failed), flush=True)
    finally:
        for path, text in before.items():
            open(path, "w").write(text)
print(f"== faults: {seen} of {len(names)} seen")
sys.exit(seen != len(names))
