# Trying to understand ripgrep with Strata

ripgrep at commit 496a9db (23 December 2026). Everything here was **ran it**, on 25 December 2026, unless it says something else.
Pictures are in `ripgrep_pictures/`, which isn't in the repository, only on the computer this was done on. The questions were written down before the project was opened (`ripgrep_pictures/questions.txt`).

## 1. The short version

- 12 questions. Plain searching and reading was better for 6, Strata for 3, and 3 were a draw.
- Strata was best at "who has this trait", "what does this change touch" and "how do these two connect".
- It was worst where the code hands work to something else: **a macro, a closure, a thread**. There the way just stops, and Strata says "No way" or "Nothing uses these". That's wrong, not only incomplete.
- "In order" isn't in order. `run(parse())` shows `run` first. Probably a small fix.
- Nothing says *when* a branch is taken. So the shortest way to a printed line goes through three rare cases, and not through what `rg cart` really does.
- Benchmarks and examples count as the program. They push `main` out of the list of starting points.
- Best single picture: `W` from a function to another one. It even goes through a trait.
- First to do: follow macros, nest closures, show the condition on each step, put benchmarks away.

## 2. What we found

### How it was counted

A Strata step is one thing you do: a search with Enter, a key, a click, or one screen of scrolling. A plain step is one search or one piece of a file read.
Steps are what was really done, so other people will get other numbers. **These counts favour plain reading.** Whoever did this reads 200 lines at once and
doesn't get tired or lost. A person sees about 60 lines at a time. It also can't say how many seconds anything takes, or how flying over the map feels.
And ripgrep is a famous project: some of it was known before. That helps both ways of working.

### Per question

| # | Question | Strata | Right? | Plain | Better |
|---|---|---|---|---|---|
| 1 | Where does it start, what are the big steps? | 8 | yes, but `parse` comes last and it runs first | 2 | plain |
| 2 | From `rg cart` to a line on the screen | 19 | the pieces yes, the way no. The line that prints is missing | 9 | plain |
| 3 | How is work split over threads? | 9 | only by reading the code in the boxes | 5 | plain |
| 4 | What do I touch for a new flag? | 5 | all the Rust places. Missed `rg.zsh` | 3 | Strata, if it knew about `rg.zsh` |
| 5 | How does "no permission" reach the exit code? | 7 | the last link is missing | 2 | plain |
| 6 | Who has `Matcher` and `Sink`, which one is used? | 4 | the list yes. "Where they're made" misses the real one | 3 | Strata |
| 7 | What do `M`, `W` and `S` turn out to be? | 5 | not answered. Worked out by hand | 3 | draw: neither says it |
| 8 | Who owns the searcher, how long does it live? | 5 | who owns it yes. "One per thread" only from a comment and the code | 2 | draw |
| 9 | What do its own macros make, who uses them? | 5 | wrong: says the functions behind them are unused | 2 | plain |
| 10 | What does `pcre2` switch on? | 3 | all the lines in the code. Not Cargo.toml | 2 | plain, just |
| 11 | Why memory maps only sometimes? | 4 | yes, with the reason | 3 | draw |
| 12 | What breaks if `find_at` changes? | 4 | yes, and clearer. Not that outsiders use it | 1, but 37 lines to sort | Strata |

### What went wrong, question by question

**1. Start.** Search `main`: the first hit is `build.rs`, not the program (`q1_search_main.png`). Then `D`: a good list, about 5 screens long.
- `match run(flags::parse())`: the strip shows `run` with everything under it, and `parse` at the very bottom (`q1_d_parse_last.png`). In Rust `parse` runs first. The title says "in order".
- The condition is cut off: `…reads() == 1 => search(&args, mode)?` (`q1_c_main_down.png`). The whole line is `Mode::Search(mode) if args.threads() == 1 => …`. The part that decides is what got cut.
- "Everything it can set off: 1920 functions." True, and no help.

**2. From the command to the line.**
- `W` from `search_parallel` to `StandardSink::matched` gives 10 steps, with the line for each (`q2_d_way.png`). Wonderful to read. But it goes through reading from the keyboard, then multi-line search, then the lines *after* a match. `rg cart` does none of those.
- ripgrep's own trace says so: `searching using generic reader` for a folder, `searching via memory map` for one named file. (Done with the installed ripgrep 16.0.0, not with this commit.)
- All the functions of the real way are in "On some way: 32", on the right. You can't pick from it: no "go through this one" and no "not through that one".
- What puts it on the screen is `bufwtr.print(...)`, main.rs line 212. It's a library's function, so it's in no list and on no card. On the map a label, `Stats::add_assign`, lies right on top of that line (`q2_a_search_parallel.png`).
- `D` on `SearchWorker::search` spends most of its 5 to 6 screens on unpacking and preprocessing. The usual case, `search_path`, is the last card.

**3. Threads.**
- `D` on `search_parallel`: `WalkParallel::run`, and *after* it, next to it, `build_from_result` and `search` (`q3_g_closure_after_run.png`). They look like the next step. Really they're inside what's given to `run`, and run many times, on other threads, while `run` is busy.
- `W` from `Worker::run` to `SearchWorker::search`: **"No way from the one to the other"** (`p1_no_way_thread.png`). There is one: the closure sits in `FnVisitorImp.visitor`, and `visit` calls it (walk.rs line 1443). The text below blames a library. All of this is the project's own code.
- `U` on `Worker::run`: 20 functions, 13 of them in the benchmarks. `main` isn't in the first six of "It can start at" (`q3_e_worker_up.png`).
- `Stack::push` and `Worker::send` are under **"Only looks at it"**. They hand out the work. `Deque` comes from a library and changes with only `&self`. Strata knows Cell, Mutex and six more by name (`src/graph.rs` line 157), not this one.
- Good: searching `std::thread::` gives all 8 lines at once (`q3_c_search_thread.png`). And the `Worker` type with its comments explained the whole idea in one screen (`q3_f_worker_type.png`).

**4. A new flag.** The best walk of all. Trait `Flag` → an example, `Mmap` → `LowArgs.mmap`: "Changed by 1, Read by 1", with the lines (`q4_c_lowargs_mmap.png`).
- Missing: `crates/core/flags/complete/rg.zsh`. It's written by hand, and `ci/test-complete` fails when a flag isn't in it. It isn't Rust, so it isn't on the map. `zsh.rs` reads it with `include_str!`, and Strata doesn't show that either.
- You have to think of the trick yourself: "take one that's like mine and see who knows it".

**5. An error on its way.** `err_message!` → `U` is fine (`q5_b_err_up.png`). Then it breaks:
- `set_errored` decides that the exit code is 2. Strata: no "used by", no "What leads here". `W` to it: **"No way"** (`p2_no_way_macro.png`). It's called inside the macro `err_message!` (messages.rs line 91), and names inside `macro_rules!` aren't links (`q5_a_err_message.png`).

**6. Traits.** The list is right: 3 types, 5 with tests on. Two things mislead.
- "Where they're made" for `Matcher` lists two examples and a test helper. The program itself makes its matcher with `RegexMatcherBuilder::build_many`. That's not in the list, and nothing says the list isn't complete.
- Three different types are called `RegexMatcher`. Only the small grey path tells them apart.
- "Called by 37" starts with 25 rows that only pass the call on (`M::find_at` and so on).

**7. Generics.** Nothing says that `W` is `termcolor::Buffer` with threads and `StandardStream` without. You read three functions and know the library. Resting on a local name like `searcher` shows nothing (`p5_rest_on_search.png`). Resting on `RustRegex` does, and well (`p6_rest_on_m.png`).

**8. Who owns it.** `D` on `SearchWorker` is clear: what's inside, solid or dashed (`q8_a_holds.png`). "Nothing keeps one" is right too: it's a local value. But the answer to "how long" is one line, `let mut searcher = searcher.clone();` inside the closure. Strata doesn't point at copies.

**9. Macros.** In "What nothing uses", ripgrep's own folder has 5 entries, **and all 5 are wrong or misleading**: `messages`, `ignore_messages` and `set_errored` (used in macros), `ALLOC` (used by its `#[global_allocator]`, and switched off here), and `PatternMatcher::PCRE2` (switched off here). Of all 139, 37 are in the benchmarks (counted from the badges, `q9_a_unused.png`). Rust runs those itself. Strata does say "a hint, not a verdict".

**10. A feature.** Searching `feature = "pcre2"` and Enter gives 9 lines in 7 places, on the map too (`q10_b_feature_on_map.png`). Great, if you know to type that.
- Code that's off looks just like code that's on (`q10_c_matcher_pcre2.png`). It even counts a `?` in there as "Gives up here".
- `PCRE2`: "nothing makes it". Better: "only with the feature pcre2".
- The package `grep` ties all of this together. Its `lib.rs` has only `pub extern crate` lines. It isn't on the map, and not under "Not on the map". Only `grep/examples` is there.

**11. Why.** Searching `mmap_choice =` jumps straight to the 10 lines of comment with the reason (`q11_c_line.png`). As good as it gets.

**12. What breaks.** `find_at`: "Implemented by 4, Used by 4", with the lines (`q12_b_find_at.png`). A plain search gives 37 lines, 24 of them in one test file, and you sort them by hand. Two gaps: search puts the trait's own `find_at` *below* its four versions (`q12_a_search_find_at.png`), and nothing says this package is published, so other people's code breaks too.

### What the pictures show

About 50 were looked at, most at 1600x913, four at 2560x1400.

| Distance | What works | What doesn't |
|---|---|---|
| Far, 1600x913 (`q0_front.png`) | calm. Pointing at a folder shows only its own arrows (`m7_rest_on_flags.png`) | only `ripgrep` says what it's for. In a higher window nearly all do (`b1_2560_front.png`), and that's the best sentence on the screen |
| | | 5 of the 17 boxes are benchmarks and examples, as big as the real ones, in the top rows |
| | | arrows go behind boxes. The way in `q2_d_way.png` seems to pass through `ignore/examples` and `flags`. It doesn't |
| | | two boxes called `searcher`, one small word apart |
| Middle, folder (`m1`, `m3`, `m5`) | types with "8 members, 17 functions" | **names that don't fit are gone.** In `m1_flags_folder.png` about 49 of 108 flags are empty boxes (counted by eye). In `m5_searcher_folder.png` tall empty boxes have only a line, with room for three lines of text |
| | | the short names are big, the long ones tiny. Size seems to mean "important" and means "short" |
| | | text is cut in half in `ColorError` (`m3_printer_folder.png`) |
| | | `JSON` with 3 members is as tall as the whole folder (`b2_2560_click.png`) |
| Middle, file (`m2`, `m4`, `b4`) | `b4_2560_standard.png` is excellent: what it takes, what it's for, what it calls | even there one big box has no name |
| | | the list of `defs.rs` has 906 rows (`m2_defs_file.png`) |
| Close (`q1_b`, `q3_f`, `q7_b`) | very readable. The number and dot on each member are great | labels at the edge lie on top of the code |
| | | `matcher.rs 8`, `matcher.rs 12`, `matcher.rs 3`, `lib.rs 20`, `lib.rs 19`: which ones? (`q6_a_matcher.png`) |
| Strip | the best part of Strata | in a 2560 window it stays narrow, with half the map empty next to it (`b3_2560_strip.png`) |
| Tests on (`m8_tests_on.png`) | | many boxes move, so you lose your place |

Search: typing `walk.rs` opens the example, not the 3,051 lines that matter (`m6_walk_file.png`).

### What worked really well

`W` across a trait. A member's changes and reads, line by line. The groups on a type. Searching a line and landing in it. Peeking at a name. Every answer had a file and a line to check it with.

### Real gaps, and things that were only hard to find

**Real gaps:** macros, closures, threads, library calls that do something, when a branch is taken, what generics become, switched-off code, files that aren't Rust, the missing `grep` package.

**There, but hard to find:** the real way (in the list on the right, not on a card), the sentence for each folder (rest on it, or make the window higher), `feature = "..."` as a search, the trait's own function (last in the results), `main` (behind "6 more"), the four "Look closer" lists (below the edge at 1600x913).

## 3. Ideas for Strata

Ordered by how many of the 12 questions each one would have helped.

**1. Say when. Questions 1, 2, 3, 10, 11.**
*"When does it go this way?"* Each line between two cards gets its condition: `when args.threads() == 1`, `when haystack.is_stdin()`, `otherwise`. In `W`: click such a line, choose "not this way", and the way is drawn again. And "through here" on any row of "On some way".
Data: the `if`, `match` arm or `else` around a call, from `syn`, which Strata already uses. The rest is the same search with something left out. Medium.
Can go wrong: long conditions, and early `return`s that act like an `if`. Quite sure: it's the one thing that made a right answer mislead.

**2. Closures belong to who gets them. Questions 2, 3, 5, 8.**
*"Does this run now, later, or somewhere else?"* In `D`, calls inside a closure sit *inside* a box under `WalkParallel::run`: "what's given to `run`". If a thread is started with it: "on other threads".
Step one (medium): only nest them, and never say "no way" when a closure was handed over on the way. Say "from here on it's in a closure given to `run`".
Step two (big): connect `(self.visitor)(entry)` to the closure. `research/10_more_tools.md` has a tool that does it.
Can go wrong: too many possible closures for one call. Then "one of these 3". Sure about step one, less about step two.

**3. Put benchmarks, examples and `build.rs` away, like tests. Questions 1, 3, 9, 12.**
*"What's the program itself?"* Off by default, a second box next to "Tests". In searches and in "It can start at": the program first. `#[bench]` is never "unused".
Data: the folder, and Cargo's own list of targets. Small.
Can go wrong: in a library the examples are the best way in. So keep them on when there's no program. Very sure.

**4. Look inside macros. Questions 5, 9, and the list of unused things.**
*"What does `err_message!` do?"* `set_errored` and `message!` become links in the macro's own code, and `D` goes through it.
Data: names in a `macro_rules!` body with a path (`crate::messages::set_errored`) or a `!`, looked up by name. Mark them "found by name". Better but slower: ask rust-analyzer what one use turns into. Medium.
Can go wrong: `$name` parts can't be known, and a wrong guess hurts trust. Until it's there: take everything named in a macro off the unused list. That part is small. Very sure.

**5. The real order. Questions 1, 2, 3.**
Sort calls by where the call *ends*, not where its name starts. `parse()` ends before `run(...)` does, so it comes first. `a.b().c()` stays right. Closures are the exception, so do number 2 first, or leave them where they are.
Today it takes the links in the order of the text (`src/graph.rs`, `calls`). Small. Can go wrong: loops and `return`. Very sure, because "in order" is a promise.

**6. What you can't see is switched off. Questions 6, 9, 10.**
*"Is this in my program?"* Code that's off is dim, with a word at the side: "only with pcre2". On the front page: the features, whether they're on, and how many places each touches. Click: the same page as the search.
Data: `cfg` lines from `syn`, features from Cargo.toml. What's on: Cargo. Medium. Can go wrong: `any(...)` and `not(...)`. Then show the text as it's written. Sure.

**7. Doors to the outside. Questions 2, 3, 5.**
*"Where does it touch the screen, a file, a thread?"* A thin card for library calls that do something: prints, opens a file, starts a thread, waits for a lock.
Data: rust-analyzer knows where a name comes from. A short list of names says what it does. Medium.
Can go wrong: the list is never complete. `termcolor` wouldn't be in it by itself. So also let a note add one. Fairly sure.

**8. What it turns out to be. Questions 6, 7, 2.**
*"What is `W` here?"* Step one: rest on any local name and see its type, straight from rust-analyzer. Small.
Step two: on a function with `M`, `W`, `S`, a row for each: "`M`: RegexMatcher (regex)", with who passes it in. Medium to big.
Can go wrong: long types. Cut them, with a click for all. Sure about step one.

**9. "Show me one like it". Questions 4, 12.**
*"What do I touch if I add one more?"* On a type like `Mmap`: every place that knows it, in one list: its `impl`, its line in `FLAGS`, its member in `LowArgs`, where that's read, its test. Plus files that aren't Rust and contain `no-mmap`, as "found by text".
Data: there already, except the text files. Medium. Can go wrong: `mmap` is also in 60 lines of old measurements. Skip big data files. Fairly sure.

**10. Copies and threads on "What it holds". Questions 3, 8.**
"Copied at main.rs:185, in a closure given to `run`." Data: `.clone()` calls and their type. Medium. Not so sure: one question, one project.

**Small repairs:**
- Break long names at `_` over two or three lines. A box with room never stays empty.
- Labels at the edge: with the folder when names repeat (`regex/matcher.rs 8`), and never on top of the lit function's code.
- "Only looks at it" → "Takes only `&self`" when a library type is behind it.
- "Where they're made": add functions that give one back (`build_many`), or say "and maybe elsewhere".
- Group rows that only pass a call on: "25 only pass it on".
- Put the package `grep` under "Not on the map", with the reason.
- Rank `walk.rs` with 3,051 lines above the example, and a trait's function above its versions.
- At 1600x913: a shorter sentence in the folder instead of none.
- Say "published: others may use this" on `pub` things in a package that's on crates.io.

## 4. Not worth it, and why

- **Counting everything that can happen.** "1920 functions" and "343 members" answered nothing. Smaller numbers with a condition would.
- **A picture of threads over time.** The type `Worker` and one good list explained it. What was missing is where the closure goes.
- **Drawing how long borrows live.** Question 8 needed "copied here", not lifetimes. Round one said the same.
- **Search in plain English.** "write matching line to the screen" found nothing (`q2_c_search_words.png`). But `print` and `thread` did, and every comment is searched already.
- **More arrows on the far map.** All the confusion there came from arrows, none from a missing one.

## 5. What we couldn't confirm

- How any of this feels for a person, and how fast it is. The step counts say nothing about that.
- If the order of the ideas holds for other projects. This is one project and 12 questions, picked by the same reader who answered them.
- Which functions the last part of `rg cart` goes through. The trace confirms "generic reader". From there on it's reading the code.
- If sorting by the end of a call is right everywhere. It was thought through, not tried.
- Why the line for memory maps says "10 or fewer files". This copy has only 30 commits, so the history is cut off.
- If rust-analyzer can give what a generic becomes fast enough for a whole project.
