# The tools around cargo, and what Rust people really struggle with

Collected on 26 December 2026. It goes on from `research/03`, `12` and `13` and doesn't repeat them.

**How to read this**

- **[ran]** = we ran it here with cargo and rustc 1.100.1 (stable), on tiny test files, or on a copy of Strata itself (14,251 lines, 152 build steps, 32 threads). A laptop is slower.
- **[read]** = we read the report, the paper, the docs or the repository page ourselves.
- **[claim]** = the maker says so; not checked.
- **[search]** = only seen in a search result, the page itself not opened.
- Survey numbers are shares of people who *answered*. People who fill in a Rust survey like Rust. Those who left are few in it.

---

# The short version

1. **The compiler already says where a borrow starts, where it clashes and where it's used last**, with exact line and column, on stable, in `cargo check`'s JSON. A borrow picture for *failing* code needs no nightly tool. [ran]
2. **The most common errors aren't borrow errors.** In a small student study (6 people) they were wrong types and names that can't be found, and all borrow errors together took 3.4 % of the repair time. But most serious readers of the Rust book get no further than the ownership chapter.
3. **People don't know why cargo rebuilds** (23 % call it a big problem) and **47 % never heard of `--timings`**. The answer can be drawn on a crate map: "this changed, so these seven were rebuilt".
4. **Since 12 November 2026 cargo itself reports unused dependencies.** Three popular tools lost most of their reason. But the message is only plain text, not in the JSON. [ran]
5. **The trait tool with the best proof (Argus) finds causes much better (84 % against 38 %), but the gain in fixing is smaller and less certain (50 % against 32 %)**, and needs one fixed nightly.
6. **What a map adds to these tools is always the same thing: place.** Which box, who depends on it, what else is hit. Where a tool's answer has no place in the code (formatting, licences, versions), a map adds nothing.

---

# Part B. What people struggle with

(Part B stands first because it decides which tools matter.)

## B1. The yearly survey

State of Rust 2025, 17 November to 17 December 2025, 7,156 finished answers, published 2 March 2026 ([post](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results), [report](https://raw.githubusercontent.com/rust-lang/surveys/main/surveys/2025/annual-survey/report/annual-survey-2025-report.pdf)) [read]. The 2026 survey has no results yet.

"Which aspects present non-trivial problems to your productivity?" (6,653 answers):

| Pain | Big problem | Could be better | Not an issue |
|---|---|---|---|
| Slow compiling | **27.3 %** | 54.7 % | 18.0 % |
| Disk space (`target`) | **22.2 %** | 50.2 % | 27.6 % |
| Debugging | **19.9 %** | 41.1 % | 39.0 % |
| Async code that fits any runtime | 17.6 % | 38.0 % | 44.4 % |
| Splitting code across crates (orphan rule) | 15.8 % | 43.8 % | 40.4 % |
| Editor support | 14.0 % | 38.9 % | 47.1 % |
| Structured concurrency in async | 13.7 % | 38.7 % | 47.6 % |
| Binary size | 13.7 % | 47.3 % | 38.9 % |
| Writing correct unsafe | 11.0 % | 36.3 % | 52.7 % |
| Borrow checker refuses *valid* code | 9.5 % | 42.8 % | 47.8 % |
| Unclear compiler errors | **7.4 %** | 34.7 % | 58.0 % |
| Missing docs of the language or std | **4.4 %** | 17.6 % | 78.0 % |

Two things to notice. Errors and std docs, the things a "helpful" tool would first think of, are near the bottom. And this question has no line for learning lifetimes, for traits, macros or reading code, so it can't tell us how bad those are. (2024, 6,862 answers: compiling 25.2 %, debugging 21.2 %, disk 17.7 %. Disk space grew the most.)

**How good people say they are** (9,851 answers over the years) [read from the chart]: productive 56.8 % (42.3 % in 2022), "useful code, but it's a struggle" 23.3 %, only simple programs 18.2 %, can't write it 1.8 %. So about 4 in 10 still struggle or are new.

**Why former users stopped** (358 answers over 2024 and 2025) [read from the chart]. 2025: will use it when there's a chance 60.7 %, prefer another language 33.3 %, no longer have the chance 32.1 %, **too difficult to learn 24.9 %**, missing libraries 7.7 %, missing tools **5.5 %**. Better tools alone don't bring people back. Easier learning might.

**Error codes:** 58.0 % say they use the long explanations behind error codes (6,606 answers). The survey team had expected less ([post](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results)).

**How people learn:** documentation 86 %, books 85 %, **reading the source of crates 63 %** (7,385 answers over the years).

## B2. The compile time survey

June and July 2025, over 3,700 answers ([post](https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results), [report](https://raw.githubusercontent.com/rust-lang/surveys/main/surveys/2025/compiler-performance-survey/report/compiler-performance-2025-report.pdf)) [read].

| "Which do you most struggle with?" (2,463) | Big problem |
|---|---|
| Waiting for a rebuild after a small change | **45.6 %** |
| cargo and the editor block each other | **35.9 %** |
| Waiting for errors to show up in the editor | 29.0 % |
| `check` and `build` don't share their work | 23.1 % |
| **cargo rebuilds everything and I don't understand why** | **23.1 %**, and 27.5 % "could be better" |
| `check` and `clippy` don't share their work | 22.3 % |

- 55 % wait more than ten seconds for a rebuild (their worst project).
- 86.8 % look at errors in the editor, 60 % (also) in the terminal.
- After every change: `cargo check` 37 %, `cargo build`/`run` 32 %, `clippy` 26 %, `test` 12 %.
- **Hardly anyone looks where the time goes.** `cargo build --timings`: 18.9 % use it, **46.8 % never heard of it**. `cargo-llvm-lines`: 6.1 % use it, 70.9 % never heard of it.
- 42 % never tried anything to make builds faster.
- Of 152 people who left Rust: compile times were *the* reason for some 13 % and one of the reasons for some 32 % (the post says "around 45 %" together).
- The team itself says what is missing: tools that answer "**which code had to be recompiled after a given source change**" and "**which macros take the longest or produce the largest output**", without knowing the compiler's insides.

## B3. The debugging survey

2026, over 2,300 answers ([post](https://blog.rust-lang.org/2026/09/07/rust-debugging-survey-2026-results/), 7 September 2026) [read].

- 46 % use a debugger now. 81 % of the others find printing easier or faster.
- What hurts: values shown badly 74 %, can't print a variable 55 %. 51 % had trouble stepping, most of it in async (28 %) and macros (23 %).
- `println!` and `dbg!` are the most used tools of all.

## B4. Which errors people really hit

Only one count could be used here, and it's a small one. JetBrains also published a list from its RustRover users (2023), but its site refused our reader, so nothing from it is in here.

**Students, 2023.** 6 students of a compiler course, 6,334 saved builds; how much of the *repair time* each error cost ([REVIS](https://arxiv.org/pdf/2309.06640), table 1) [read]:

| Error | Share of repair time | Average |
|---|---|---|
| E0308 wrong type | 26 % | 69 s |
| E0425 unknown name | 22 % | 58 s |
| syntax | 9.7 % | 33 s |
| E0599 no such method | 9.2 % | 60 s |
| **E0004 a `match` misses a case** | **7.3 %** | 110 s |
| E0061 wrong number of arguments | 4.7 % | 48 s |
| E0277 lacks a trait | 3.7 % | 32 s |
| E0507, E0597, E0596, E0382 (borrowing) | **3.4 % together** | E0597 the slowest of them, 119 s |

**The surprise:** borrowing is what people *talk* about. In this count, wrong types and names that can't be found come first. Borrow errors are rarer, but an E0597 ("doesn't live long enough") is one of the slowest to fix (4th of all codes, 7 cases). Weak spots: 6 students, who already knew some Rust by then; and people avoid borrow errors with `clone`, which no count sees.

## B5. Learners and ownership

- 36 learners could name *why* a program is refused, but often fixed it in a wrong or wasteful way. A lesson built on a clear model raised test scores from 48 % to 57 % (342 people) ([2023](https://arxiv.org/pdf/2309.04134)) [read in part].
- The Rust project's interviews (about 70): "Borrow checking and ownership is a hard topic that basically every beginner struggles with", and "Rust experts don't really complain about the borrow checker anymore". Beginners "basically completely ignore async while learning". People ask "which crates can they trust" ([20 March 2026](https://blog.rust-lang.org/2026/03/20/rust-challenges)) [read]. **Careful:** the first version of this post was *retracted*, because a language model had helped to write it. What stands is a shorter version, which the author still stands by, without quotes or numbers. `research/13` cites it without saying so.
- The follow-up about learning ([25 June 2026](https://blog.rust-lang.org/2026/06/25/vision-doc-journeys-to-learning-rust)) [read]: "a handful of conversations". Experienced people struggle by writing their old language in Rust; many feel guilty about `clone`; "I actually did not understand the borrow checker until I spent a lot of time writing Rust".

- **Where readers of the Rust book stop.** 62,526 readers, 13 months. Of the 33,013 who did more than a few questions, *most did not get past chapter 4*, which is ownership. After that people drop off evenly. Only 2 % answered something in chapter 19 ([2024](https://arxiv.org/pdf/2401.01257)) [read in part]. The authors warn that some may simply have read enough. Asking "**why** doesn't this compile" taught more than "does it compile".
- **Pictures of borrowing: people like them, nobody has proven they help.** The best evidence is [RustViz](https://web.eecs.umich.edu/~comar/rustviz-vlhcc22.pdf) (2022, about 300 students in four semesters, makers' own tool) [read in part]: 47 % called the pictures "very helpful" and 46 % "helpful". There was **no group without the pictures**, so the effect isn't measured. [REVIS](https://arxiv.org/pdf/2309.06640) had 3 users. We found no experiment for RustOwl, and didn't look further for Aquascope than `research/03`.
- **What the RustViz students complained about is a to-do list:** arrows and lines on top of each other, targets too small to point at, looking back and forth between code and picture, and not knowing what a line means without a legend. "I wish there was an easier way to tell if the lines represented ownership, immutable borrowing, or mutable borrowing by just looking."

## B6. Leaving Rust, in their own words

- [Leaving Rust gamedev after 3 years](https://loglog.games/blog/leaving-rust-gamedev/) (April 2024, [1,484 points, 972 comments](https://news.ycombinator.com/item?id=40172033)) is by far the loudest [read in part]. More than 100,000 lines written. The main complaint: "the borrow checker forces a refactor at the most inconvenient times". Then: slow rebuilds because of proc macros, and no hot reloading. None of its headings is about reading code.
- "Why I Left Rust" (May 2023, [861 points](https://news.ycombinator.com/item?id=36101501)): the page is gone (404), so we can't say what it argued.
- Async has the steadiest stream of critical posts: [603 points in 2021](https://news.ycombinator.com/item?id=26406989), [446 in May 2026](https://news.ycombinator.com/item?id=48019163), and [449 for "Futurelock"](https://news.ycombinator.com/item?id=45774086) (October 2025), a way for async code to hang that no compiler message mentions.
- Too few posts to count anything. The surveys in B1 and B2 are better evidence.

## B7. What people look up

The most voted Rust questions on Stack Overflow (read on 26 December 2026 through its public interface):

| Question | Votes | Views |
|---|---|---|
| `String` or `str`? | 1,098 | 242,000 |
| How do I join strings? | 654 | 616,000 |
| `iter` or `into_iter`? | 535 | 183,000 |
| **How do I print the type of a variable?** | 515 | 259,000 |
| Why can't I store a value and a reference to it in one struct? | 462 | 74,000 |
| **How can I include a module from another file of the same project?** | 346 | **327,000** |
| What is this question mark operator? | 322 | 141,000 |
| Cargo hangs, "waiting for file lock" | 313 | 191,000 |

Questions by tag: cargo 2,384, borrow checker 1,894, lifetimes 1,870, traits 1,838, tokio 1,278, generics 1,181, macros 581. Votes pile up over years, so this shows old beginner questions best.

`mod` from another file, with 327,000 views, is a question about *where things are*. That's Strata's home ground, and the owner's wish for smart `mod.rs` handling hits a real need.

## B8. Can a visual, spatial tool help? The strict list

"By level" is our reading of the sources above.

| Pain | Who | Can a map or picture help? |
|---|---|---|
| Wrong type, missing trait (E0308, E0277, E0599) | all | **Partly.** The two ends are often in different places: "expected because of *this* signature". Show both ends together. Inside one line, text is enough |
| Name, import or module not found (E0425, E0433, E0432, E0412) | new | **Mostly no picture: a fix.** "It lives here, add this `use`" in one click. The map can show *where* it lives |
| `mod`, files and crates | new | **Yes.** It is about place. A file that no `mod` mentions should stand out |
| Borrowing, inside one function | new, middle | **Yes, but in the code, not on the map.** Marks in the margin from "starts" to "last used" |
| Structs with lifetimes, self references | middle | **Partly.** "Borrows from" can be shown on a type. The way out is a design change, no picture does that |
| Trait bounds, `Send`, long chains | middle, expert | **Yes, as a short list or tree, not a graph.** See Argus below |
| Async: where does it wait, why isn't it `Send` | middle, expert | **Partly.** Marks in the code. What happens while it runs needs a recording |
| Async: cancelling, hanging | expert | **Hardly.** Nothing that reads code finds it for sure |
| Macros | all | **No picture.** Show the expanded code of one macro on a click (`research/12`) |
| Slow builds: why, and what does it cost | all, big projects | **Yes, on the crate map.** Best fit of all the pains that top the survey |
| Slow builds: the speed itself | all | **No.** But Strata must not make it worse (see Traps) |
| Disk space | all | **No picture.** One number and one button |
| Debugging, seeing values | all | **Partly.** Tests on the map, yes. A new debugger, no |
| Finding a crate | new | **No.** It's a search and trust problem. A link is enough |
| Reading std docs | new | **No picture.** The comment and the source next to the code, yes. Only 4.4 % call the docs a big problem |
| Unclear error text | new | **A bit.** Lay the parts of the message on the code they talk about |

---

# Part A. The tools

State on 26 December 2026. "Last change" is the date of the last push to the repository, from GitHub. Versions and licences from crates.io. Short licence names: MA = MIT or Apache 2.0.

## A1. In every toolchain already

| Tool | The question | Output | Time on Strata's code [ran] | On a map? |
|---|---|---|---|---|
| `cargo check` | Does it compile? | JSON, [stable shape, new fields may be added](https://doc.rust-lang.org/rustc/json.html) | 32 s first, **0.5 s** after a change | **Yes.** Errors on their boxes, visible from far away |
| `clippy` (over 800 rules, [list](https://rust-lang.github.io/rust-clippy/stable/index.html)) | Is there a better way to write this? | the same JSON, with ready fixes | 3.5 s first, **0.9 s** after a change | In the code. On the map only a quiet count, off by default |
| `rustfmt` | Is it laid out well? | writes the file | 0.5 s for all files | **No.** Do it on saving, never mention it |
| `rustc --explain` | What does this error mean? | Markdown text with an example, offline | 0.02 s | Next to the error. 58 % say they use these texts |
| `cargo tree -d` | Which crate is in here twice, and because of whom? | text only; `cargo metadata` has JSON | 0.1 s | **Yes**, on a crate view |
| `cargo build --timings` | Where did the build time go? | a web page, with the numbers inside as JSON | part of the build | **Yes**, on a crate view |
| `cargo build -v` | **Why was this rebuilt?** | text, "Dirty" lines | part of the build | **Yes**, see A3 |
| `cargo doc` | What does this offer? | web pages; JSON only on nightly | 2.5 s without libraries | **No.** Strata has the comments already |
| `cargo fix`, `clippy --fix` | Just repair it | writes files | – | as one step in the history |
| `cargo info`, `add`, `remove`, `update` | Dependencies | text | – | plain buttons at most |

Each finding in the JSON says whether its repair is safe: `MachineApplicable` is surely right, `MaybeIncorrect` may not be. Only the first kind may ever be applied without looking. [read, ran]

## A2. What the error JSON really holds

This is the most useful thing we tried. Six small wrong programs, stable compiler, `--error-format=json`. [ran]

**Borrowing.** Every message brings all its places, each with file, line, column and a role:

| Error | Places in the JSON |
|---|---|
| E0502, E0499 | "first borrow occurs here" · "second borrow occurs here" · "**first borrow later used here**" |
| E0505 | "binding declared here" · "borrow occurs here" · "move out occurs here" · "borrow later used here" |
| E0597 | "binding declared here" · "borrowed value does not live long enough" · "dropped here while still borrowed" · "borrow later used here" |
| E0382 | "move occurs because this type isn't `Copy`" · "value moved here" · "used here after move", and where the called function takes ownership |

From "borrow occurs" to "later used" is exactly the invisible `{ }` that the owner draws by hand in `borrow_check.rs`. With this, the picture can be exact for the errors people get, with no guessing and no nightly.

What it does **not** give: the same for code that *compiles*. That needs the compiler's inner data (`research/12`, point 8: `--emit=mir` has it on stable, but without line numbers).

Also check: the wording ("later used here") is plain text and can change. Sort by error code and by which place is the main one, and always keep the original words as a fallback.

**Traits.** For `need(vec![Some(No)])` where `No` lacks `Clone`, the notes come in order: "required for `Option<No>` to implement `Clone`" → "*1 redundant requirement hidden*" → "required for `Vec<Option<No>>`" → "required by a bound in `need`", the last with file and line, and a repair ("add `#[derive(Clone)]`"). So the chain is there for simple cases. It gets cut in the middle, and the steps in between have no place.

**Async and threads.** `spawn(work())` with an `Rc` kept across an `.await` gives: the call, the variable with its type, **the exact `.await`**, and the bound that asks for `Send`. Four places, often in different functions. In a normal editor it's a wall of text.

**Many errors at once.** The JSON doesn't say which error causes the others. Strata knows who uses what, so it can offer: "these 14 are all in places that use `load`, which has an error itself". That is a guess and must be worded as one.

## A3. "Why was this rebuilt?", the best unused answer

- On stable, `cargo build -v` prints for each crate `Dirty b: the dependency a was rebuilt` or `Dirty a: the file src/lib.rs has changed`. It's text, not JSON. [ran]
- **Even adding a comment to a library made cargo rebuild the crate that uses it.** [ran] So what a change costs depends on *which crate* the file is in and who hangs on it.
- On nightly, cargo keeps a log of each build with times and reasons (`-Zbuild-analysis`), and there are `cargo report rebuilds`, `timings` and `sessions` ([docs](https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#build-analysis)). Not stable in 1.101 or in the notes for 1.102. The log is JSON, one line each. On a stable toolchain the setting only prints a warning.
- The numbers behind `--timings` sit in the page as `UNIT_DATA`: per crate start, length, time split into "frontend" and "codegen", and *whom it held up*. For Strata: 152 steps, 72 s from nothing. The longest: `x11rb-protocol` 29 s, `read-fonts` 22 s, Strata itself 21 s, `naga` 21 s. [ran] No promise that this shape stays; the choice of a JSON format was [removed in cargo 1.94](https://doc.rust-lang.org/nightly/cargo/CHANGELOG.html).

## A4. Dependencies

| Tool | The question | Output | Alive? | Licence | For Strata |
|---|---|---|---|---|---|
| **cargo itself**, since [1.100](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/) (12 Nov 2026) | Which dependency is unused? | warning **as text, not in the JSON** [ran] | – | MA | use this one |
| cargo-shear 1.14 | the same, plus dev-dependencies, plus **files no `mod` reaches** | JSON | 24 Dec 2026 | MIT | good second opinion; doesn't compile. rust-analyzer finds lost files too ([`unlinked-file`](https://rust-analyzer.github.io/book/diagnostics.html)) |
| cargo-machete 0.10 | the same, by searching text | JSON | 21 Dec 2026 | MIT | "fast (yet imprecise)" in its own words |
| cargo-udeps 0.1.61 | the same, by compiling | text | Oct 2026 | MA | needs nightly. No reason left |
| cargo-outdated 0.20, `cargo upgrade` (cargo-edit 0.13) | What is old? | JSON / text | Dec / Oct 2026 | MIT / MA | a list, not a map |
| cargo-audit 0.23 | Known security holes? | JSON | Dec 2026 | MA | see below |
| cargo-deny 0.22 | Holes, licences, doubles, sources | JSON lines, SARIF | Dec 2026 | MA | for build servers |
| cargo-vet 0.10 | Has someone I trust read this crate? | not checked | Dec 2026 | MA | for companies |
| cargo-geiger 0.14 | How much `unsafe` is in my libraries? | not checked | Oct 2026 | MA | a number without meaning. Skip |

**Something nobody uses:** a security notice in the RustSec database can name the *functions* that are affected ([format](https://github.com/rustsec/advisory-db#advisory-format)). We counted: 364 of 1,674 notices do, and 216 of 895 from 2025 and 2026. We found no sign that cargo-audit compares them with your code (searched its change list only). Strata knows which library functions you call. So for about one in four recent notices it could say: "you call the affected function, here and here", or "you don't call it directly". The second must never sound like "you're safe": another library may call it.

## A5. Tests

| Tool | The question | Output | Alive? | Licence | On a map? |
|---|---|---|---|---|---|
| cargo-nextest 0.9.154 | Which tests fail, which are slow? | JSON, [still marked experimental](https://nexte.st/docs/machine-readable/libtest-json/) | Dec 2026 | MA | **Yes**: run it from the test's box, result on the box. No doc tests |
| cargo-llvm-cov 0.9.4 | Which lines ran? | JSON, LCOV | Dec 2026 | MA | **Yes.** `research/12` point 9 did it without this tool |
| cargo-mutants 27.1 | **Which change would no test notice?** | JSON files, written while it runs, [shape may change](https://mutants.rs/mutants-out.html) | Dec 2026 | MIT | **Yes, for one function.** For all: a build and a test run per change, so very slow |
| insta 1.49 | Did this output change, and is that fine? | files to accept or reject | Dec 2026 | Apache 2.0 | No. Its own tool does it |
| [cargo-affected](https://github.com/max-sixty/cargo-affected) 0.4 | **Which tests does my change touch?** | JSON | Sep 2026 | MA | **Yes**, a great question. "Extremely early" says its author; take the idea |
| [cargo-crap](https://github.com/minikin/cargo-crap) 0.13 | Which functions are complicated *and* untested? | not checked | 24 Dec 2026 | MIT | Two facts side by side are enough. Not one score |

## A6. Speed and memory

| Tool | The question | Output | Alive? | Licence | On a map? |
|---|---|---|---|---|---|
| samply 0.13 | Where does the time go? | Firefox profiler file, opens in a browser | Dec 2026 (last release Feb 2025) | MA | **Partly.** "Time in here" on functions is good. Linux needs a system setting changed first |
| flamegraph 0.6 | the same | picture (SVG) | Dec 2026 | MA | The picture is its own thing; don't redo it |
| criterion 0.8, divan 0.1 | Is it faster than before? | JSON through [cargo-criterion](https://bheisler.github.io/criterion.rs/book/cargo_criterion/external_tools.html) | Dec / Jul 2026 | MA | No. One number on a benchmark at most |
| **hotpath 0.34** | Which of *these* functions is slow or allocates, async too? | live view in the terminal, reports | Dec 2026, 1.3 million downloads in 90 days | MIT | You must mark functions in your code. New to us |
| dhat 0.3 | Who allocates? | file for a web viewer | **asleep**, last change Feb 2025 | MA | No |
| cargo-bloat 0.12 | What makes the program big? | JSON | **asleep**, last change May 2024 | MIT | Per crate, as one number. 13.7 % call size a big problem |
| cargo-llvm-lines 0.4 | Which generic function is copied most often? | text | Aug 2026 | MA | Good fact on a generic function, for experts |
| `-Zmacro-stats` | **How much code does this macro make?** | text, nightly only, [never to be stable](https://doc.rust-lang.org/unstable-book/compiler-flags/macro-stats.html) | – | – | In one [100,000 line project](https://nnethercote.github.io/2025/06/26/how-much-code-does-that-proc-macro-generate.html) macros more than tripled the code; dropping a few saved about 20 % build time |
| cargo-show-asm 0.2, [Compiler Explorer](https://github.com/compiler-explorer/compiler-explorer) | What machine code comes out? | text; JSON for the list | Dec 2026 | MA / BSD | No. Experts have it |
| rust-analyzer's [memory layout](https://rust-analyzer.github.io/book/features.html) | How big is this type, where are the gaps? | asked per type | – | MA | One line on a type ("24 bytes, 7 unused"). 33 people voted for it at RustRover (`research/13`) |

## A7. Is my unsafe or threaded code right?

| Tool | The question | Needs | Alive? | Licence |
|---|---|---|---|---|
| [Miri](https://github.com/rust-lang/miri) | Does this test do something forbidden? | nightly; much slower than running | daily | MA |
| [loom](https://github.com/tokio-rs/loom) 0.7 | Does it hold in every order of threads? | tests written for it | Nov 2026 | MIT |
| [shuttle](https://crates.io/crates/shuttle) 0.9 | the same, by trying at random | tests written for it | Dec 2026 | Apache 2.0 |
| [Kani](https://github.com/model-checking/kani) 0.69 | Does it hold for *every* input? | a proof function; Linux or Mac | daily | MA |
| [cargo-careful](https://github.com/RalfJung/cargo-careful) 0.4 | Miri's little sister, faster | nightly | Oct 2026 | MA |

For few people, and all of them answer with text at one place. A "run under Miri" button on a test with `unsafe` behind it is the most a map can add.

## A8. Async while it runs

| Tool | The question | Needs | Alive? | Licence |
|---|---|---|---|---|
| [tokio-console](https://github.com/tokio-rs/console) 0.1.14 | Which tasks are there, which one hangs? | a line in your program and the flag `tokio_unstable` | last release Oct 2025, last change Aug 2026 | MIT |
| [dial9](https://tokio.rs/blog/2026-03-18-dial9) 0.5 | What did tokio do in that second? | the same flag for full detail; own runtime setup | daily, 3.4 million downloads in 90 days | Apache 2.0 |

tokio-console **knows the file and line where each task was started**, and sends everything in an open format (gRPC). It warns about tasks that lost their waker, that wake themselves all the time and that never give way. So "3 of these are running now, 1 is stuck" on the `spawn` in the map is possible. But it changes the program, and only tokio users get anything. dial9 is new to us and is growing fast: it records, and you look later.

## A9. For library makers

cargo-semver-checks 0.52 (MA, Dec 2026) asks "did I break my users?". It aims for no false alarms and always gives file and line. cargo-public-api 0.53 (MIT, Dec 2026) lists what's public, and needs nightly. Good for a "before you publish" button. Few people publish libraries.

One surprise: [docs.rs hosts the JSON of a crate's docs](https://docs.rs/about/rustdoc-json) for releases since 23 May 2025. So the public parts of two versions of a *library you use* can be compared **without nightly**: "you call 6 functions of this crate, 2 changed". cargo's own output can't do that. Not tried.

## A10. Watchers, playgrounds, finding crates

- **bacon** 3.27 (Dec 2026, **AGPL 3.0**: don't copy its code) runs `check` again after each save and lists what's wrong, first error first. It is "designed for minimal interaction" in its own words. Strata should feel like that.
- **Rust Playground** and **evcxr** (0.23, MA) answer "what does this little thing do?". Real need for beginners, no map needed.
- **Finding a crate:** the advice in a [June 2026 thread](https://users.rust-lang.org/t/newbie-how-do-i-choose-a-crate-from-all-those-on-docs-rs/140896) is lib.rs, blessed.rs, downloads, last release, who uses it. All of that is on web pages. We found no study.
- **cargo-hack, cargo-msrv** test all features or find the oldest Rust that works. For build servers.

## A11. Tools that draw types, traits, async or memory: do they help?

| Tool | Shows | Proof that it helps | Usable by Strata? |
|---|---|---|---|
| **[Argus](https://github.com/cognitive-engineering-lab/argus)** (MIT, last change Sep 2025) | why a trait bound fails, as a tree you unfold | **Best proof here.** 25 people: found the cause in 84 % against 38 % of tries, median 3 against 10 minutes. **Fixed it in 50 % against 32 %**: borderline by one test (p = .07), clear by another (p = .03) ([paper](https://arxiv.org/pdf/2504.18704), makers' own study) [read] | Not directly: fixed to `nightly-2025-08-20` and the new trait solver, "research software" |
| RustOwl, Aquascope, RustViz, REVIS | lifetimes and borrows | liked, never compared with going without (B5) | see `research/03` |
| tokio-console, dial9 | tasks over time | none found; heavy use | A8 |
| cargo-call-stack | the deepest stack | none found | asleep since Oct 2024, nightly |
| top-type-sizes | big types and futures | none found | nightly, and a fresh build each time |
| BugStalker 0.4 (MIT, Nov 2026) | a debugger made for Rust | none found | 191 downloads in 90 days |

**What Argus teaches, in its authors' own observations:**
- Start at the *deepest thing that failed*, not at the top. People preferred that view; the full tree was used in 24 % of tasks.
- Short type names. Nobody needed the full path once.
- Links from type names to their source. Several people said they'd use the tool for that alone. They looked at source code in 73 % of tasks, at documentation in 31 %.
- "Several participants reported feeling overwhelmed", and some chased things that weren't the problem. More picture isn't more help.

**This field is about to move.** The new trait solver has been on by default in nightly [since August 2026](https://blog.rust-lang.org/2026/08/21/enabling-next-solver-on-nightly), and the team says it has "not yet spent too much time on error messages". The next borrow checker is on in nightly [since August 2026 too](https://blog.rust-lang.org/2026/08/04/enabling-polonius-alpha-on-nightly) and accepts code that is refused today. Its stable date was "prior to the end of the year"; the notes for [1.101](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/) don't mention it. So a borrow picture must take the *compiler's* word and never use rules of its own. Those would be wrong within months.

---

# Which questions does nobody answer today?

"Nobody" means: we looked and found nothing. A small tool may exist.

| Question | Closest thing today | Could Strata? |
|---|---|---|
| **"What does a save in this file cost me?"** Which crates rebuild, about how long | cargo tells you afterwards | **Yes.** Who depends on whom is known; times come from the last build |
| **"Why did all of this rebuild?"** as a picture | text with `-v`; a nightly report | **Yes**, stable text |
| **"Where does this borrow start and end?"** in code that compiles | RustOwl, on nightly | only partly, see A2 |
| **"Which of these 30 errors do I fix first?"** | bacon: the first one | **Yes**, as an honest guess |
| **"What do I really use from this library, and where?"** | nothing found | **Yes.** `research/12` point 11 has the data |
| **"What breaks if I take this dependency out, or upgrade it?"** | remove it and look | **Yes** for taking out; upgrading perhaps, with the docs.rs JSON |
| **"Does this security notice touch code I call?"** | nothing found | **Yes**, for one notice in four or five |
| **"Which tests come through the function I just changed?"** | cargo-affected, very early | **Yes**, `research/12` point 9 |
| **"Which macro makes my build slow?"** | `-Zmacro-stats`, nightly, text | not on stable |
| **"Can this async code hang or be cut off halfway?"** | nothing for sure | **No.** Don't pretend |

---

# What we couldn't confirm

- **Error frequencies are thin.** Six students in 2023. Nothing newer found, nothing by experience level.
- **State of Rust 2026:** no results found.
- **Why people left:** 358 answers in two years, and 152 in the build survey. Small.
- **No study found** on choosing crates, on reading std docs, or on what's hard about async and macros. For those we have only posts, votes and the project's interviews.
- **The big tools weren't run:** nextest, llvm-cov, mutants, samply, shear, machete, tokio-console, dial9, hotpath, Argus. What we say about them comes from their pages.
- **How often `Dirty` text and `UNIT_DATA` changed before** wasn't looked up.
- **Whether cargo-audit or cargo-deny use the function names** in security notices: not checked in their code.
- **JetBrains' two posts about common errors** refused our reader, so they weren't used.
- Survey numbers printed as rotated labels were read from the drawn charts.

---

# What Strata should take from this

Small, medium and large are guesses from reading, not measured.

## Must have

1. **Errors live on the map and in the code.** `cargo check` after a pause or a save, read as JSON. A box with an error is marked, even from far away, and the mark counts up through file and folder. *Why:* an editor without this is no editor; 87 % read errors there. 0.5 s after a change on Strata's own code. *How hard:* medium. Rust-analyzer can run the check itself and pass it on.
2. **All places of one error at once.** Click an error: every place it names lights up, joined in order, with the compiler's own words at each. Two places in two files stand side by side. *Why:* the common errors (wrong type, missing trait, `Send`) have their two ends in different places, and this is what space is good for. The data is complete and stable. *How hard:* medium.
3. **The borrow helper, first for errors.** A mark in the margin from "borrow starts" to "last used", with the clash in between. Off until there's a borrow error or you switch it on. *Why:* it is the owner's `{ }` idea, exact and on stable, and ownership is where many learners stop. *How hard:* medium for errors. Large and shaky for code that compiles; do that later, if at all.
4. **Safe repairs with one click**, only those marked `MachineApplicable`, as one step in the history. For names that aren't found: "it's in `shop::cart`, add `use`". *Why:* unknown names took 22 % of the repair time in the small student study. *How hard:* small to medium; rust-analyzer offers the imports.
5. **The long explanation next to the error** (`--explain`), folded in. *Why:* 58 % use it, it's offline and takes 0.02 s. *How hard:* small.
6. **Format on save, silently.** *How hard:* small.

## Great

7. **"What does this cost to build?"** on the crate level: length of the last build per crate, who waited for whom, and after a rebuild "this changed, so these were built again". *Why:* the loudest pain of all, half of the people never saw a tool for it, and the Rust team itself says it's missing. It is a *graph* question. *How hard:* medium. It reads text and a web page without promises, so it must be allowed to fail quietly. For a project with a single crate there's little to show; then hide it.
8. **What I use from a library**: a library as one box, with only the functions you call and from where. Plus "unused" (cargo says so), "in here twice" (`cargo tree -d`), and later "affected by a security notice". *Why:* four small questions, one place. *How hard:* medium.
9. **Tests on the map:** run a test at its box, red or green on it, and "tests that come through here" on a function. *Why:* debugging is third in the survey, and 81 % of those without a debugger say that printing is easier: they learn by running the code. *How hard:* medium, see `research/12` point 9.
10. **Which error first.** Put errors whose cause may sit in another broken function under that one. Say "probably". *How hard:* small once 1 stands.
11. **A file no `mod` mentions stands out**, with "add `mod x;`" next to it. *Why:* 327,000 views for that question. rust-analyzer reports it. *How hard:* small.
12. **The trait chain as a short list**, deepest failure first, short names, each a link. From the plain JSON, for simple cases. *Why:* that's what helped in Argus. *How hard:* medium. Look again when the new trait solver is stable.
13. **clippy, quiet**: after `check` is clean, in the code only. *How hard:* small.

## Skip

- **Lists dressed up as maps:** outdated versions, licences, `cargo vet`, `unsafe` counts. No place in the code, so a map adds nothing.
- **Our own profiler, flamegraph or debugger.** Good ones exist. At most, later, read a samply file and write "12 % of the time" on a function.
- **Live async view.** Needs changes to the user's program and only serves tokio. Maybe as an add-on much later.
- **Miri, loom, Kani, assembly, binary size.** Few people, one answer at one place; the terminal does it.
- **Mutation tests for the whole project.** Far too slow. For one function it's a fine later idea.
- **A crate search.** A web link to lib.rs or blessed.rs does it.
- **A health score** made of clippy, coverage and size. A number nobody can act on.
- **A tab for each tool.** People have questions, not tools. Results belong on the thing they're about.

---

# Traps

1. **Two cargos fight over one lock.** 36 % call "cargo and my editor block each other" a big problem. Strata's own checks must use their own folder (rust-analyzer has `cargo.targetDir`), but that costs disk space, the second biggest pain: one check and build of Strata's code took 2.8 GB. Say it, and offer to clean up.
2. **Speed here is not speed there.** Our 0.5 s is one crate on 32 threads. 55 % wait over ten seconds for a rebuild of their worst project. Never block typing or drawing on cargo, and show old results as old.
3. **Text that isn't promised.** `Dirty` lines, the `--timings` page, unused dependency warnings, the wording of labels. Each can change every six weeks. If it can't be read, show the original text, never an empty or wrong picture.
4. **cargo's own warnings aren't in the JSON** (1.100.1, [ran]). Reading only the JSON misses unused dependencies.
5. **Own borrow rules.** The compiler's are changing right now. Only draw what it says.
6. **Too much red.** While someone types, everything is broken. Wait for a pause; keep the last good map; show one error well, not 40.
7. **Pictures without proof are the normal case.** Only Argus was compared with going without, and it doubled the finding, not the fixing. For borrow pictures, draw few lines, use one clear sign each for owner, shared and mutable, and keep it all on the code itself (see B5). Try the borrow helper on a few real beginners before building the big version.
8. **Fixed nightly versions.** Argus, RustOwl, udeps, public-api, macro-stats. One of them in the core and Strata breaks with the next Rust.
9. **Checking runs code.** `cargo check` runs build scripts and macros of the project. A project from a stranger should be asked about first.
10. **The name.** There is a [`cargo-strata`](https://crates.io/crates/cargo-strata) on crates.io (0.5.2, 4 December 2026): it checks which crates and modules may depend on which, and its settings file is called `strata.toml`. `strata` itself is taken too (2019, unused). Matters if Strata puts a file into people's projects or is published.
