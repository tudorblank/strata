# What to build next

26 December 2026. This puts files 09 to 14 together into one list. **Steps 1 to 4 of the order (part 8) are built.** The rest isn't.

**How to read this**

- **Checked** = tried or read a second time for this page, in Strata itself.
- **Tried** = one of the files 09 to 14 ran it, and it wasn't repeated here.
- **Idea** = nobody ran anything.
- **Work** is small (a few places in the code), medium (a new part) or big (several parts that lean on each other). No days: we have nothing to base them on.
- "Helps 8 of 24" counts the hard questions in [ripgrep](11a_using_it_on_ripgrep.md) and [tokio](11b_using_it_on_tokio.md) that the idea would have helped with, by those files' own count.

---

## 1. The short version

1. **Plain search beat Strata on 13 of 24 hard questions.** Strata won 6, and 5 were a draw. The one answering was a program that reads fast and never gets lost, so the count is too kind to plain search. But the reasons are real.
2. **Strata loses where the code hands work to something else:** a closure, a macro, an `.await`, a function kept in a member. The way stops there. Sometimes Strata then says something that isn't true.
3. **So first repair what it says.** A tool whose promise is "looked up, never guessed" can't afford a wrong sentence. There are eleven, below.
4. **Then two things matter most:** the strip must say *when* a step is taken and must not stop at those places, and you must be able to see *what changed since a moment you choose* and what of it you haven't read.
5. **One line of code makes tokio open in 11 s instead of 28.** Checked, and the map is the same.

If only three things get built: **part 2, A1 and B1.**

---

## 2. First: repair what isn't true

| # | What Strata says or does | What's true | Where | Work |
|---|---|---|---|---|
| 1 | `W` from tokio's `spawn` to `Harness::poll`: "The shortest way: 10 steps" | tokio promises `spawn` doesn't poll. The step `poll: poll::<T, S>,` only *stores* a function. Strata takes each function name for a call | `src/links.rs`, where `call` is set. `syn` knows if a `(` follows | small |
| 2 | "Nothing uses these" lists ripgrep's `set_errored`, `messages` and `ignore_messages` | macros of the same project use them | leave out what a `macro_rules!` names. Real links: A3 | small |
| 3 | "No way from the one to the other", and a sentence about libraries | in ripgrep a closure in the project's own code connects them | the sentence: "No calls lead there. A closure, an `.await` or a stored function may" | small |
| 4 | "What it calls, in order" shows `run` before `parse` in `run(parse())` | `parse` runs first | sort by where the call *ends*: `calls` in `src/graph.rs` | small |
| 5 | A deleted function isn't under "Gone" when another file has one with the same name and owner | it's gone | `find_gone` in `src/map.rs`. Take care: what only *moved* must not count as gone | small |
| 6 | "Nothing changes it once it's made", about `Waiter.waker` | three functions change it, with `with_mut` | `FROM_INSIDE` in `src/uses.rs` misses `with_mut`, `fetch_update`, `fetch_xor`, `fetch_max`, `fetch_min`, `compare_exchange_weak`. tokio has 85 of those | small |
| 7 | `poll_read(self: Pin<&mut Self>)` "uses up its TcpStream" | it only borrows it. About 500 functions in tokio are like that | `signature` in `src/holds.rs` | small |
| 8 | "Types that have it: 1", about tokio's `Schedule` | 4. Three are written `impl Schedule for Arc<Handle>` | count `Arc<X>`, `Box<X>`, `&X` for `X` | small |
| 9 | `TcpStream::connect` isn't on the map, and nothing says so. About 160 functions are missing like that | they're in a macro inside an `impl` | `src/files.rs` looks into such macros around whole items, not inside an `impl` | small |
| 10 | "unused" at `Mutex.resource_span` | it's switched off here | say "off here" | small |
| 11 | boxes with room but without a name, like ripgrep's `flags` folder | the name didn't fit on one line | break names at `_` and `/`, or write them smaller | small |

All eleven were **checked**. For 9, `connect` was checked; the 160 come from a rough script.

**Built on 26 December 2026,** and asked again on the same cases. What came out different from the table:

- 1: `src/calls.rs` finds the calls. A function that's only passed on has its own list, "Passed on by". "What can this affect?" and "Tests that reach it" still follow those, because they do need it.
- 2: a name that any macro of the project writes is left out, and Strata says how many. So a really unused function with a common name can hide there.
- 4: what's in a closure or an `async` block comes after the function that gets it.
- 6: a member with a `Cell`, a `Mutex` or an atomic in it never gets "Nothing changes it once it's made" anymore.
- 9: a macro in an `impl` that isn't normal code is on the map as itself.
- 10: also for functions, and those aren't in "Nothing uses these" anymore. rust-analyzer doesn't know the names of switched-off code. In three projects that was right each time, except for `#[proc_macro]` functions and `const _`, so those are skipped.

Two go with them, because they cost almost nothing:

- **Open faster.** `"diagnostics": { "enable": false }` in `src/rust_analyzer.rs`. tokio: 28.0 s → 11.0 s, and 35.9 s → 19.2 s the first time. Every part of the map was the same. **Checked** in Strata itself. Small projects gain little.
- **Benchmarks, examples and `build.rs` put away like tests.** They push `main` out of "It can start at", and `#[bench]` functions are listed as unused. Keep examples on in a project without a program: there they're the best way in. Helps 6 of 24.

---

## 3. A. Follow the code where it goes

*The questions: "How do we get here?", "When?", "Which one really runs?" The most asked ones, on trackers and in studies ([13](13_what_people_need.md)).*

### A1. Say when a step is taken
- **You see:** a small line above each step in the strip: `if haystack.is_stdin()`, `for each of paths`, `otherwise`. Click it: "not this way", and Strata looks for another.
- **Why:** both tests found this alone. The shortest way to a printed line in ripgrep goes through three rare cases, and nothing says so. **Helps 8 of 24**, more than anything else.
- **From:** `syn`. **Tried:** all of ripgrep in 0.25 s, 4,184 of 14,033 calls sit behind a condition.
- **Work:** medium. **Can go wrong:** long conditions, and a `return` higher up that also decides. Say "and it hadn't left before".
- **How sure:** quite. No study tested it.

**Built on 26 December 2026** (`src/when.rs`). What came out different:

- "Otherwise" became `unless ...`, with the condition. That says more.
- A `return`, `break` or `continue` higher up shows as its own condition. A `?`, a crash or an `a[i]` in between is listed as "can stop before that", with its lines.
- Of all the shortest ways, it takes the one that needs the least.
- The way to `search_path` in ripgrep: 4 steps, 7 conditions. "Not this way" at "one thread" gives the one through `search_parallel`.
- Run over 44,448 files of other people's code: 1.1 million conditions, no crash. Opening tokio took 11.7 s before and 11.8 s after.
- Behind a condition: 104 of 281 calls in mini-redis, 2,121 of about 11,600 in ripgrep, 2,906 of about 20,000 in tokio.

### A2. Don't stop at a closure, an `.await`, a `?` or a stored function
- **You see:** the strip goes on, with a word for *how*: "given to `run`", "on another thread", "waits for", "turns the error into", "keeps it in `Vtable.poll`". Dashed when it doesn't run right there.
- **From:**

| | Source | Tried |
|---|---|---|
| `.await` | rust-analyzer, asked on that word | yes, in two files: 0.3 s for tokio |
| `?` | the same | yes: every one in code that's on, in tokio |
| who gets a closure | `syn` and rust-analyzer | yes, ripgrep: 52 go to its own functions |
| where that closure is called | the same | 39 of those 52 |
| a function in a member | "Made by" and "Read by", which Strata has | a rough copy of the links: the false way was gone |

**`.await` and `?` built on 26 December 2026.** tokio has 1,055 `.await`s that lead to a `poll` of its own, nearly all in tests, and 7 `?`s that make another error. `Mutex::lock` sets off 83 functions now, before it was 10. `Acquire::poll` shows the 10 functions that wait for it. In a normal program it gives much less: mini-redis has 5 `?`s and no `.await` of its own, ripgrep 5 and none. An `async fn` was a call already.

It also showed an older mistake: in tokio, about 610 names led to the wrong function, because macros like `#[tokio::main]` put their own calls on your last line. That's repaired.

**The rest built the same day** (`src/given.rs`). Strata follows a closure, an `async` block, a function's name and an unfinished `async fn` through variables, arguments, members and results:

- mini-redis: none of 33 is lost. ripgrep: 12 of 828 closures. tokio: about half, because `spawn` keeps its future as a raw pointer and many files are switched off here.
- `Worker::run` to `SearchWorker::search` in ripgrep, and `RawTask::poll` to `Harness::poll` in tokio: both said "No way", both work.
- Only W goes through them, and only when calls alone don't lead there. In U and D they'd connect everything.
- "Several closures for one call" became "one of 7", and each can be refused.
- For the everyday functions of the standard library and tokio, a small table says what they do with it: "in another task", "right there, once or not at all". Others only get their name.

- **Helps** 6 of 24 for closures, 5 for stored functions, 3 for `.await`.
- **Work:** small for `.await` and `?`, medium for the rest. Build it in that order.
- **Can go wrong:** several closures for one call. Say "one of these 3".
- **How sure:** very, it's where the way stops today.

### A3. Links inside macros
- **You see:** `set_errored` is "used through `err_message!`", and `D` goes through the macro.
- **From:** rust-analyzer writes out one use of the macro. Put that in its memory for a moment and ask the usual questions. The file on disk isn't touched. **Tried** for three names, 0.4 s.
- **Work:** medium. **Can go wrong:** another use can take another branch, and a macro nobody uses can't be asked.
- **How sure:** very that it's needed, fairly that this way works everywhere.

### A4. Where two halves meet
- **You see:** no calls lead from A to B, so: "They meet at `ScheduledIo.waiters`": one side puts something in, the other takes it out.
- **Why:** queues, wakers and channels never call each other. **Helps** 5 of the 12 in tokio.
- **From:** who changes and who reads each member. Strata has it.
- **Work:** medium. **Can go wrong:** counters meet everywhere. Show at most five, numbers last.
- **How sure:** the least sure of this group. Four pairs in one project, with a rough script: three found, one of those without the most important meeting place. **Try it on three more projects before building.**

### A5. Which one runs here
- **You see:** at a call through a trait: "StandardSink, SummarySink or JSONSink, seen in this project". Other words for `dyn`, which is chosen while running.
- **From:** rust-analyzer. **Tried:** 0.7 s for ripgrep. Following a generic back through its callers found a type for 85 of 146 calls.
- **Work:** small to show what a generic is at one call, medium for the list.
- **Can go wrong:** saying "always". The right word is "seen here".
- **How sure:** very that people want it: 91 reactions at rust-analyzer for going to the code that runs. Helps 5 of 24.

---

## 4. B. Know your own code again

*The question: "The helper worked all evening. What's different, and do I still understand it?"*

Four small studies found that people know less about code an AI wrote for them, or at least gain nothing (35, 52, 54 and 15 people). In another, 83 of 88 didn't notice that the AI had done something bad on purpose, partly because they hardly looked at the code. **No study shows that a map fixes this.** What it can do is make looking easier.

### B1. Changed since when, and what have I read
- **You see:** "Changed since" gets a choice: the last commit, `main`, any commit, **since I last looked**. Each changed function has an open circle, which you fill when you understand it. Change it again and it opens again. "14 of 31 read".
- **From:** git. `src/changes.rs` compares with one old version already. What you've read is a list of fingerprints next to your notes, not in the project.
- **Work:** small for the choice, medium for the circles.
- **Can go wrong:** filling circles without reading. CodeScape has this already, and nobody measured it.
- **How sure:** very about the need, weakly about the fix.

### B2. Say what kind of change it is
- **You see:** "new", "only moved", "takes something else now", "only the inside changed", "can crash now". And on the map: "`cart` uses `payment` now, 2 lines".
- **Why:** 11 of 12 people with a picture of what changed in the structure said they saw better how a change fits in. Opinions, no comparison.
- **From:** both versions through `syn` for the first part. New arrows between folders need the old links too: keep the last map at each commit.
- **Work:** medium. **Can go wrong:** moved code that looks new. Repair 5 comes first.
- **How sure:** medium.

### B3. Read a change in a good order
- **You see:** the strip with all changed functions, callers before what they call. Never the alphabet.
- **Why:** with 106 people, one of two planted mistakes had 64 % lower odds of being found when its file came last. For the other the place made no difference.
- **Work:** medium, and small after B1. **How sure:** that order matters, medium. That *this* order is best, not at all.

### What B1, B2 and B3 became (built)
- **Since when:** the last commit, the main branch, any commit, branch or tag, or your last look. Choosing another one doesn't read the project again: 0.3 s for a month of tokio, instead of 8.
- **Your last look** is a copy of the Rust files in Strata's `memory/`. So it works without git, and a helper can commit as often as it wants in between.
- **What kind:** checked with `rustfmt`. We let it rewrite 957 files of ripgrep, tokio and mini-redis at another width. That should give only "comments or layout". The first version was wrong for 634 of 5,567 pieces, because rustfmt also adds commas and braces. Now for 4.
- **Gone:** a file that's switched off on this system made 219 false ones in tokio. Now ripgrep and tokio have 1 each over their last 39 and 29 commits, the same as a separate count of the names.
- **The order** is callers first, and one button turns it around. Nobody has shown which is better, so you choose.
- **Not built:** showing a new arrow on the map itself. It's a list on the front page, and it's only sure when Strata saw the old version.
- **Still true:** nobody has measured that circles help. They only say what you said.

### B4. Keep this way as a tour
- **You see:** a button on the strip. You get the stops and an empty line at each for your own sentence. Don't fill them with AI: writing them is the part that may teach you.
- **Work:** small to give you the lines to paste into your notes. This is also the first step to writing notes on the map.
- **How sure:** low to medium.

---

## 5. C. Get into a project you've never seen

### C1. Its own introduction, and "Start here"
- **You see:** the whole text at the top of a file or folder, with its titles, found by search. On the front page: the README's first lines, each `main`, the examples, what's public, the types most others hold.
- **Why:** tokio explains the states of a task in 179 lines. Strata shows three words of them: "The task module". It cost a whole question.
- **From:** the `//!` lines. Strata reads them already and cuts them after one sentence.
- **Work:** small. **Can go wrong:** the most used type can be a boring one. Offer places, don't say "this is the important one".
- **How sure:** very about the text. "Where do I start?" is the most common question, but no list was ever tested.

- **Built.** The text of a file that isn't on the map itself is on its folder's page. "What's public" is one list per library, and sits behind one line if the project has a program.

### C2. Switched-off code looks switched off
- **You see:** gray, with the reason: "only on Windows", "only with `pcre2`". On the front page, the list of features.
- **From:** rust-analyzer, exact per piece. **Tried:** 0.4 to 0.6 s. It needs the setting from part 2 switched on for a moment. **Tried** too.
- **Work:** small for the gray, medium for switching features. **Helps 6 of 24.** **How sure:** very.

- **Built, without switching features.** The reason costs 0.1 to 0.2 s. rust-analyzer pretends to be in miri (a checker that runs Rust) unless you tell it not to: that made 47 pieces of tokio look switched off that aren't. A whole file that's off isn't on the map, only in the list.

### C3. A test shows how it's used
- **You see:** on a function, the shortest test that calls it, open. Strata knows the tests, but shows only a list.
- **Work:** small. **How sure:** medium. Choosing the best test is the hard part.

### C4. What did this test really run?
- **You see:** a button on a test. What didn't run fades. ripgrep goes from 2,802 functions to 721.
- **From:** normal, stable Rust with `llvm-cov`. **Tried:** a 10 s build, then 0.1 to 0.25 s per test.
- **Work:** medium. **Can go wrong:** it *runs* the project's code. "Strata only reads" is a rule, so this is a decision and not a detail. Only on a click, only one test, built outside the project.
- **How sure:** quite. The one thing on this list that shows what happened instead of what can happen.

### C5. A look into a library, and doors to the outside
- **You see:** rest on `notified()`: its first line and its comment. In the strip, a thin card where the code prints, opens a file or starts a thread.
- **From:** answers rust-analyzer gives already and `src/links.rs` throws away.
- **Work:** small for the first, medium for the second. **Helps 6 of 24.** Never the whole library: each step in finds more functions than the last.
- **How sure:** fairly.

---

## 6. D. Later, or only if somebody misses it

| Idea | Why not now |
|---|---|
| **Rules that know libraries**: "only `storage` uses `sqlx`" | good, and easier after C5. In rust-analyzer's own guide at least 4 of the 7 rules a program can check are about libraries |
| **Paste an error**: a crash trace becomes the strip | small, starts where experts start. Async traces are mostly library steps, so after A2 |
| **Usually changes together** | the only thing here that isn't in the code. tokio: right 52 % of the time, one arrow away only 10 %. Needs a project with a long history |
| **Who deals with this error** | after `?` is in A2 |
| **Async: a lock held while waiting** | a classic bug, and `cargo clippy` finds it already. Strata would only show it |
| **The last map at once** | 0.2 s to read instead of 11 s. See first if 11 s is enough |
| **Group folders by package** | still a good idea. tokio's `runtime` with 78 files in one flat box says the same: also group folders *in* folders |
| **Notes that travel with the project** | only for teams |
| **Let an AI helper ask Strata** | in studies, exact links saved a helper reading, but it didn't clearly solve more. Try it by hand first |

---

## 7. Not worth it

- **What Iris has the most of:** scores, 65 rules, patterns it recognises. Its links are found by name, and it can't link at least 4 in 10 method calls, by a rough count ([09](09_iris.md)). Copying that would cost Strata the one thing it's better at.
- **AI text on every box.** In two studies (32 and 86 people) explanations didn't clearly make people understand more. A vague one made them *more sure and less right*.
- **"The most important files" by a formula.** It found 1 of 13 that the authors name.
- **Finding future bugs, health scores, "who knows this".** Weak proof, and none of it helps you read.
- **Class diagrams.** 2 votes at RustRover, where people may ask for anything.
- **Drawing lifetimes, or what a macro writes, on the map.** One `select!` is 160 lines.
- **When a lock lets go, from rust-analyzer's hints.** They're wrong exactly when somebody lets go early.
- **3D, minimaps, all arrows at once, a matrix.** Round one said it, and nothing new speaks against it.

---

## 8. The order

| Step | What | Why then |
|---|---|---|
| 1, **done** | Part 2: the eleven repairs, the faster start, benchmarks away | nearly all small, and everything after it leans on true links |
| 2, **done** | A1, and `.await` and `?` from A2 | the biggest gain for hard questions |
| 3, **done** | B1, then B2 and B3 | the biggest gain for your own code |
| 4, **done** | C1 and the gray from C2 | small, and the first minute with a project gets better |
| 5 | A3 and A5. The rest of A2 is **done** | |
| 6 | Try A4 by hand on three projects. Decide about C4 | |

---

## 9. How sure is all this?

- **No person tested anything here.** A program answered the 24 questions. It chose the questions as well, and it knew both projects before. How Strata *feels* is unknown.
- **"Helps 8 of 24" is a judgement**, not a measurement. Nobody built the idea and tried the question again.
- **Two projects, both famous and careful.** An app written in a hurry has other problems.
- **Iris and the other tools were read, not run.**
- **The studies are small**, mostly students, mostly not Rust, and none lasted months.
- **The best test costs nothing:** next time you're lost in your own code, write down the question before you open Strata. Ten of those say more than this whole file.
