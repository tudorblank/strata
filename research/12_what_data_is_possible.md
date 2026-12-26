# What we can know about a Rust project, and don't use yet

Tried on 25 and 26 December 2026, on a computer with 32 threads. rust-analyzer 0.3.3162 (the one in `bin/`), rustc 1.100.1, LLVM 23.1.7.
Projects: mini-redis, ripgrep, tokio, and "shop", a small project written for this, with a cart, a dog and a few traps.

**[ran]** = we ran it, and the number is ours. **[read]** = read in source code. What's still open is in part 5.
The questions go to rust-analyzer the way Strata asks them, from a small Python program.

## 1. The short version

1. **Strata can open tokio in less than half the time with one setting.** `"diagnostics": {"enable": false}`. rust-analyzer's part went from 21–27 s to 9–12 s, tried again a day later with the same result. [ran]
2. **rust-analyzer already says what a generic turns into, at every call.** 18,422 names in ripgrep in 0.7 s. Follow it from call to call and you get "S is one of these three types". [ran]
3. **The arrows behind `?` and `.await` are one line of code away.** `?` leads to the `From` that turns one error into another. `.await` leads to the `poll` that runs. Strata never asks. [ran]
4. **"What did this test really run?" works today, on stable Rust**, in 0.1 to 0.25 s per test, with `llvm-cov`. With gdb we even got the order. [ran]
5. **Normal, stable `cargo rustc -- --emit=mir` writes what every `.await` waits for and what's kept meanwhile.** 0.3 s after a change. The text has no line numbers and no promise to stay the same. [ran]
6. **Code that's switched off comes with the reason, per piece**, in 0.6 s. Reading with other features takes 0.2 to 4.5 s, not a new start. [ran]
7. **Don't trust rust-analyzer's "dropped here" hints.** They say a lock goes away at the end when the code let it go earlier. [ran]

## 2. What we found

### 1. Traits and dyn — ran it

`textDocument/definition` on a call goes to the exact function if the type is known. If not, it stays at the trait. Then `textDocument/implementation` gives everything that can run.

| | mini-redis | ripgrep |
|---|---|---|
| Uses of a function's name | 858 | 18,422 |
| Lead to one exact function | 813 | 17,654 |
| Stay at a trait of the project | 0 | 246 |
| Stay at a trait of a library | 12 | 423 |
| No answer: names in examples inside comments | 33 | 99 |
| Time for `implementation` on all that stay | 0.08 s | 0.12 s |

So it's about 4 % of the calls in ripgrep, and those are the ones where a reader gets stuck.

**How many of the project's own types can run there** (ripgrep, tests left out):

| | none | 1 | 2 | 3 | 4 or more |
|---|---|---|---|---|---|
| Trait of the project (246 calls) | 5 | **89** | 25 | 27 | 100 |
| Trait of a library (423 calls) | 348 | **54** | 15 | 2 | 4 |

- `ParallelVisitor::visit` at `crates/ignore/src/walk.rs:1517` has exactly one in the project outside tests, at line 1442.
- **Strata draws the first row already** ("implemented by"). It misses the second: `rdr.read(..)` in `crates/searcher/src/line_buffer.rs:418` can run ripgrep's own `DecompressionReader::read` (`crates/cli/src/decompress.rs:419`, `:498`) and `CommandReader` (`crates/cli/src/process.rs:255`). `Read` is from the standard library, so links.rs drops the answer. 75 calls in ripgrep are like this. 54 of them are `as_ref`, which nobody cares about.

**Can we say "here it's always Cart"?** Only with four checks:

1. "In this project". If the trait is `pub`, another project can add one.
2. Types that use the trait's own default don't show up. `Flag::aliases` gives 2 answers, but 108 types have `Flag`: the other 106 run the default. If the trait's function has a body, the default is one more answer.
3. Tests add types. `ParallelVisitor` has a second one in a test.
4. `impl<M: Matcher> Matcher for &M` counts as one too, and only passes the call on.

Trap: go-to-definition on `.into()` and `.to_string()` jumps to the `From` or `Display` behind it, which is nice, but `implementation` at the same place then answers about something else.

### 2. The real type of a variable, and of a generic — ran it

| Question | ripgrep, whole project | Time |
|---|---|---|
| Type of every variable (inlay hints) | 13,123 hints, 6,825 of them types | 1.5 s |
| Hover on every use of a function | 18,422, and 9,320 say what the generics are | 0.7 s |

Hover on `searcher.search_path(&matcher, path, &mut sink)` in `crates/core/search.rs:423`:

    `P` = `&Path`, `M` = `&M`, `S` = `&mut StandardSink<'_, '_, …, …>`

And on a call through a trait it says which kind: `Self` = `dyn Flag` (picked while running) or `Self` = `S` (fixed when it's built).
In ripgrep 101 are dyn, 147 are generic. Two settings matter: `hover.maxSubstitutionLength: null`, or long types become `…`, and
`hover.documentation.enable: false`. A type hint also says where its type is defined, so it can be clicked.

**Following a generic back to real types.** `M` = `&M` isn't an answer: it's the caller's `M`. So take the caller's callers, and so on, until nothing new comes. About 60 lines, 4 s for ripgrep in Python, 5 rounds. Result for the 146 generic calls outside tests:

| Types found | none | 1 | 2 | 3 | 4 | 5 or more |
|---|---|---|---|---|---|---|
| Calls | 61 | 42 | 25 | 9 | 1 | 8 |

`Sink::binary_data` in `crates/searcher/src/searcher/core.rs:111`: S is `StandardSink`, `SummarySink` or `JSONSink`, each with `RegexMatcher` and a `Buffer` or `StandardStream`. That's what you'd otherwise dig out by hand through four files.

It isn't complete. 61 have nothing, mostly `pub` functions nobody in the project calls, or calls that arrive through a trait. Sometimes a bare `S` is left over: "and something we couldn't follow". So the words must be "seen here", not "always".

### 3. async — ran it

**Where it waits.** rust-analyzer marks `await` as a word: 210 in mini-redis, all of them, inside `select!` and `#[tokio::main]` too. It also marks names that are async.
**What it waits for.** `definition` on the word `await` leads to the `poll` that runs: `sleep(..).await` goes to `Sleep`'s in tokio, `task.await` to `JoinHandle`'s. For an `async fn` it only leads to `Future::poll` in the standard library, and the function called right before it is the answer. `typeDefinition` gives what comes out. 0.02 s for 210.
**What's started on the side.** `spawn` leads to `tokio-1.32.0/src/task/spawn.rs:164`, so it's sure, not a guess from the name. Same for `select!`, `join!` and `lock` (the std one and tokio's are two different places).

**What's kept while it waits.** `cargo rustc -- --emit=mir` works on stable Rust. For each async function the text has a "coroutine layout": every place it can stop, what it waits for, and which variables stay alive. From shop:

    ship        Suspend0 waits for Sleep   keeps guard: std::sync::MutexGuard<'_, Cart>
    ship_well   Suspend0 waits for Sleep   keeps total: u32

`ship` holds a lock while it sleeps, and that's a classic bug. From mini-redis: `Listener::run` keeps `permit: OwnedSemaphorePermit` while it waits for `accept()`. 106 stopping places in mini-redis.

- Time: 11 s the first time (it builds the libraries), 0.3 s after a change.
- It says too much sometimes: `ship_late` drops its guard before waiting, and it's still listed.
- No line numbers. "Suspend1" is the second stop. Tying it to the second `.await` in the text is our guess; `select!` and `#[instrument]` add stops of their own.

**Locks held over an `.await`.** `cargo clippy` has a rule for exactly this, `await_holding_lock`, on stable. In shop it found `ship` and the `RefCell` in `peek`, with the lock's line and the waiting line, and rightly left `ship_well` alone. 5.8 s the first time in shop; in mini-redis 10 s, then 0.5 s, and nothing found. We didn't try it on a tokio lock that's really held.

**When a lock lets go.** rust-analyzer has a hint for it (`inlayHints.implicitDrops`). `Db::get` in mini-redis: `drop(state)` at line 152, right. **But** in `Db::set` it says line 219, while the code has `drop(state)` at 212. Same in `shutdown_purge_task` (282, not 284). The source shows why: it lists each drop without looking if the value already left ([read] `crates/ide/src/inlay_hints/implicit_drop.rs`). The compiler's own MIR has it right. It also shows nothing in async functions ([issue 17514](https://github.com/rust-lang/rust-analyzer/issues/17514), open). Usable only if we skip names that were given away before.

### 4. Macros — ran it

`rust-analyzer/expandMacro` at a place gives the code behind a macro.

| | mini-redis | ripgrep |
|---|---|---|
| Macros asked | 270 | 9,982 (most counted twice: the name and the `!`) |
| Time | 0.3 s | 11.4 s |
| Calls answered | 210 of 235 | 9,042 of 9,245 |
| Derives answered | 3 of 35 | 10 of 737 |

- Your own macros, `select!`, and derives from libraries work: `#[derive(Subcommand)]` in mini-redis adds 625 lines.
- **The standard derives don't:** Debug, Clone, PartialEq, Default give nothing. Little is lost: everybody knows what those do.
- One `select!` is about 160 lines. Nobody wants to read that. Good for one click on one macro, not for the map.

### 5. Features and cfg — ran it

Ask for `textDocument/diagnostic` on each file and keep the ones with code `inactive_code`. Each has the exact lines and why:

    crates/cli/src/hostname.rs 17–21     windows is disabled
    crates/core/flags/doc/version.rs 56–68     feature = "pcre2" is disabled

ripgrep: 58 pieces, 574 lines, 0.6 s. Down to one function or a few lines in it. Strata only knows whole files today, and draws the switched-off functions like any other, without links.

**Reading with other features**, without a new start (`workspace/didChangeConfiguration` with `cargo.features`):

| Change | Time | Pieces off after it |
|---|---|---|
| shop: `loud`, which also turns on `gift` | 0.2–0.4 s | 2, the other one now |
| ripgrep: `pcre2` | 0.5–0.7 s | 58 → 54 |
| ripgrep: all features | 1.2–4.5 s | 53 |
| ripgrep: as if on Windows (`cargo.target`) | 6.7 s | 96, and a warning: some build.rs can't run |

After that the links have to be asked again. All features at once doesn't fit every project: some exclude each other. The list of features comes from `cargo metadata`.

This needs `diagnostics.enable: true`, and point 10 says to turn that off. Both work together: switch it on, ask, switch it off. Same 58 pieces in ripgrep, 0.17 s with the switching. tokio: 0.3 s, 1,212 pieces, 536 of them because `tokio_unstable` is off.

### 6. unsafe — ran it

- The word `unsafe` in front of a block, a function or an impl: `syn` has it, no question needed.
- **What needs it:** rust-analyzer marks the names. In tokio about 1,200: calls like `from_raw` and `new_unchecked`, and 169 times a `*` on a raw pointer.
- **A comment that says why it's fine.** We counted `safety` in the comment right above, or on the first line inside:

| tokio, in `src` | How many | With such a comment |
|---|---|---|
| `unsafe { }` blocks | 784 | 358 |
| `unsafe fn` | 224 | 130 |
| `unsafe impl` | 125, of which 108 are `Send` or `Sync` | 19 |

  So a missing comment is common even in careful code. ripgrep has 4 places in total, all with a comment.
- `clippy::undocumented_unsafe_blocks` does the same: in shop it found the two without and left the two with a comment alone. Stable, but off by default, and it has to build the project. Reading the text is enough.

### 7. Errors — ran it

**What a `?` does.** Ask `definition` on the `?` itself. If the error changes into another one, it leads to the `From` that does it. If not, it leads to one fixed place in `core/src/result.rs`.

| | mini-redis | ripgrep |
|---|---|---|
| `?` in the code | 129 | 551 |
| The error stays the same | 104 | 458 |
| It's on an `Option` | 0 | 27 |
| It becomes another one | 25 or fewer | 44 or fewer |
| No answer | 0 | 22: 17 in examples inside comments, 5 in switched-off code |
| Time | 0.01 s | 0.03 s |

Real ones: `src/frame.rs:297` in mini-redis (used by 3), `crates/cli/src/process.rs:66` in ripgrep (used by 4). In shop each `?` found its own `From`. On tokio: 1,505 of them in 0.06 s, and every one in code that's switched on got an answer. Strata's links.rs never asks about `?`, so those `From` functions have no arrow.
Which type becomes which is in the MIR too: `12 × ParseError -> Box<dyn Error>`, `3 × TryFromIntError -> frame::Error`.

**Up to who handles it.** For every call of an own function that gives a `Result`, we looked at what comes right after it. A rough script, 0.4 s for mini-redis:

| | mini-redis | ripgrep |
|---|---|---|
| Passed on by `?` | 96 | 374 |
| Given back as it is | 3 | 125 |
| Looked at (match, if let, a variable) | 10 | 105 |
| Crashes (unwrap, expect) | 26 | 1,021, mostly tests |
| Swallowed or thrown away | 1 | 30 |
| Couldn't tell | 19 | 75 |

`read_frame` in mini-redis: passed on by `read_response` and `next_message`, looked at in `Handler::run` and `Subscribe::apply`. That's a real answer to "who deals with it?". A variable that's looked at later, and `.map_err` that hides something, need care.

### 8. Lifetimes and borrowing — partly run

| Source | Stable? | What it gives |
|---|---|---|
| `--emit=mir` | **yes, ran it** | each move, borrow and drop of each variable, with full types. No line numbers. Text, no promise about its shape |
| the same with `-Z mir-include-spans` | nightly (ran it with `RUSTC_BOOTSTRAP=1`) | the same with lines and columns |
| rustdoc JSON | nightly (ran it the same way: 4.8 s, 0.7 MB for mini-redis) | types and signatures only, nothing about bodies |
| Polonius, RustOwl, Flowistry, Aquascope | nightly, each one fixed to its own version ([03](03_rust_tools_and_data.md)) | borrows in detail. Not run: they need a toolchain that isn't here |
| rust-analyzer's hints | yes, ran it | what a closure takes along and how (`move(&path)`), hidden lifetimes |

`RUSTC_BOOTSTRAP=1` makes a stable compiler accept nightly options. The Rust team doesn't support that. Don't build on it.
Round one's advice stands: lifetimes belong in the editor.

### 9. What happens when it runs — ran it

**Which functions a test ran, and how often.** Stable: build the tests with `RUSTFLAGS="-C instrument-coverage"`, run one, read it with `llvm-profdata` and `llvm-cov`. `cargo llvm-cov` isn't installed and isn't needed.

| | Build | Run one test and read it | Ran |
|---|---|---|---|
| mini-redis, `key_value_get_set` | 10 s | 0.1 s | 45 of 123 functions with code |
| ripgrep, `misc::columns` | 9 s | 0.25 s | 721 of 2,802 |

It gives counts per line and per branch, so also "the `None` part never ran". It works across programs: ripgrep's test starts `rg`, and both end up in the result. All 7 server tests of mini-redis one by one: under 1.5 s. So "which tests come through here?" is possible the other way around.

Traps: async functions count double (making it and running it). `llvm-cov` must fit the compiler's LLVM: here they happen to be the same version; elsewhere it's `rustup component add llvm-tools`. It's a second build, in its own folder. And it runs the project's code, more than reading does.

**In which order.** gdb was installed. A small script puts a stop on the first line of 99 functions, writes down each hit and goes on. The normal test build, nothing special:

    0.472  src/db.rs:102    DbDropGuard::new
    0.473  src/db.rs:123    Db::new
    0.473  src/server.rs:216  Listener::run
    0.474  src/db.rs:328    Shared::is_shutdown

228 hits, 0.5 s with starting gdb. It sees tasks that run in turns, and the real type behind a generic. Functions that run a million times would make it crawl, so stop counting after some hits. macOS has lldb instead.

`perf`, `samply` and `valgrind` aren't installed here, so not tried. They show where time goes, not everything that ran: a function that's done quickly is missed. `tracing` only shows what somebody marked.

### 10. Opening faster — ran it

Same questions as links.rs, libraries already built:

| Step on tokio (821 files) | Now | `diagnostics.enable: false` |
|---|---|---|
| Until ready | 2.8 – 3.2 s | 3.0 – 3.7 s |
| Kinds of names (`semanticTokens`) | **15.4 – 20.1 s** | **3.4 – 4.5 s** |
| Where 130,874 names lead | 3.0 – 4.4 s | 2.8 – 3.4 s |
| Together | **21.3 – 26.8 s** | **9.1 – 11.6 s** |
| All of it again after a save | 4.6 – 4.9 s | 4.0 s |

Why: Strata hands over all 821 files as open files, and rust-analyzer then checks each open file for mistakes. We asked file by file: the first file, whichever it was, took 14.5 s, and the other 199 together 0.7 s. That the checking is what it waits for is our conclusion from switching it off. The links are exactly the same with and without it: compared in ripgrep (53,735 names) and tokio (129,649 names), no difference.
Not handing over files that are the same as on disk works just as well: 3.4 s on tokio.
A third way: tell it at the start that Strata asks for mistakes itself (`textDocument.diagnostic` in the capabilities). Then it doesn't check on its own: 6.4 s next to 4.6 s in the same try. And the question from point 5 keeps working without switching anything.

| | Now | With it off |
|---|---|---|
| ripgrep | 5.5 – 5.6 s | 4.6 s |
| mini-redis | 2.3 s | 2.2 s |

Switching off `cachePriming` (preparing in advance) doesn't help: tokio 10.6 s instead of 9.1 s.
The first time ever, 6.6 s more on tokio, to build the macros and build.rs.

**Tried in Strata itself.** Two copies of Strata, one with that one setting, opened tokio in turn, 26 December 2026. From starting it to having the map:

| | Now | With it off |
|---|---|---|
| first time | 35.9 s | 19.2 s |
| second time | 28.0 s | 11.0 s |

Both maps were compared part by part: every piece, link and arrow is the same. (Another program was running at the time, so all four can be a bit high.)

**Keeping answers on disk.** rust-analyzer can't: [issue 4712](https://github.com/rust-lang/rust-analyzer/issues/4712), open since June 2020. Strata could keep its own. All answers for tokio: 22 MB, 3 MB packed, 0.14 s to write, 0.22 s to read. Checking that all 821 files are still the same: 0.012 s. So the second time could be under a second. If something changed, show the old map, say so, and replace it about 10 s later.

### 11. Libraries — ran it

The answers are there already: 542 of the 858 function names in mini-redis lead into a library, with file and line. links.rs drops them (`continue; // a library`). In ripgrep it's 6,440 of 18,422. The source is plain text in `~/.cargo/registry/src` and, for the standard library, in `rust-src`. rust-analyzer has read it already, and answers questions about those files without opening them.

We went further, step by step. Each step reads the functions found in the one before:

| | Functions | Calls inside them | Time | Memory |
|---|---|---|---|---|
| mini-redis, what it uses itself | 150, in 7 libraries | 285 | 0.9 s | 1.6 GB |
| step 2 | 183 | 510 | 1.5 s | 1.7 GB |
| step 3 | 254 | 540 | 1.5 s | 1.8 GB |
| step 5 | 333, in 11 libraries | 1,046 | 1.6 s | 1.8 GB |
| ripgrep, what it uses itself | 818, in 24 libraries | 1,683 | 2.8 s | 2.0 GB |
| step 2 | 694 | 2,168 | 4.0 s | 2.1 GB |

Every call got an answer. One function on a click costs next to nothing. But it doesn't get smaller: each step finds more than the last, so "everything behind it" never ends.

### 12. Three questions from the other tries — ran it

**Names inside a `macro_rules!` body.** rust-analyzer has no answer there: no definition, no use, no caller. That's why Strata calls ripgrep's `set_errored` unused. **It works with one trick:** ask `expandMacro` at one use, put the result in the place of the macro call, only in rust-analyzer's memory (`didChange`), ask the normal questions, and put the old text back. Then `set_errored` leads to `crates/core/messages.rs:144`, `messages` to 108, `stderr_error` to 157. 0.4 s for one, right after starting. One use per macro is enough to know what its body names. A macro nobody uses can't be asked, and other uses may take another branch of it.

**Under which condition a call happens.** `syn` alone. About 100 lines, 0.25 s for ripgrep: 14,033 calls, 4,184 of them behind a condition. `SearchWorker::search` in `crates/core/search.rs`:

    259 search_reader         if haystack.is_stdin()
    261 search_preprocessor   else, and if self.should_preprocess(path)
    263 search_decompress     else, and if self.should_decompress(path)
    267 search_path           none of these

Our script missed `let .. else { }` (line 333), and doesn't notice an `if x { return }` higher up. The first is easy, the second needs a note: "and it hadn't left before".

**A closure handed to a function.** `syn` says which argument it is, `definition` says who gets it. 386 in ripgrep: 316 go to the standard library (`map`, `map_err`), 12 to other libraries, 52 to the project, 6 no answer. For 39 of the 52 we found the line where it's called, and the condition there: the one from `help.rs:151` runs in `flags/doc/mod.rs:33`, inside a `while`. 10 are kept or passed on in a way we couldn't follow, like the ones for the threads in `walk.rs`. 0.13 s.

## 3. Ideas for Strata

The best ones first. "Sure" is how sure we are that it helps a reader, not that it can be built.

**A. Open big projects in less than half the time.** *"Why do I have to wait?"* Nothing to see or click. One setting in `rust_analyzer.rs`: `"diagnostics": {"enable": false}`. Small: a line. Can go wrong: little, the links were exactly the same in ripgrep and tokio. Sure: yes.

**B. The condition on each step.** *"When does it get there?"* In the strip for U, D and W, each card has a small line above the code: `if haystack.is_stdin()`, `for each of paths`, `match command is Get`. More than two: the innermost, and rest on it for the others. From `syn`. Small. Can go wrong: long conditions, and a `return` higher up. Sure: quite. It's the first thing you look for after opening the caller.

**C. Arrows behind `?` and `.await`.** *"Where does this error become another one?"* Click a `?` in the code: it goes to the `From` that changes the error, or says "stays the same". `From` functions show who uses them. Same for an `.await` on a type of your own. From `definition` on those two words. Small. Can go wrong: many arrows to the same `From`; show them on a click only. Sure: quite.

**D. "Can be one of these".** *"Which one runs here?"* A trait call gets a small number. Click it: "StandardSink, SummarySink or JSONSink. Seen in this project". With one: "here it's always RegexMatcher, in this project". Dyn and generic get different words, because dyn really is chosen while running. Library traits count too, if at most five of your own types have them. From `implementation` and hover. Medium. Can go wrong: saying "always" too early; the four checks from point 1 are needed. Sure: yes, "take me to the one that runs" was the most wanted thing in round one.

**E. Show what this test really ran.** *"What of all this happens for one simple case?"* A test gets a "Run it" button. After that the map fades everything that didn't run, functions have a count, and lines that never ran are gray. A second button plays it in order, in the strip. Pick two tests to see what only one of them does. From `instrument-coverage`, and gdb for the order. Medium for the first part, more for the order. Can go wrong: it runs the project's code, so only after a click; tests that write files or need a network; the second build. Sure: quite. It cuts ripgrep from 2,802 functions to 721, and that's still a lot.

**F. Switched-off code looks switched off.** *"Why has nothing any arrows here?"* Gray pieces with the reason: "only on Windows", "only with the feature pcre2". The front page gets the features as switches; a click reads again. From `diagnostic` and the settings. Small for the gray, medium for the switches. Can go wrong: all features at once doesn't always work. In tokio 25,000 of 197,000 lines are off. Sure: yes for the gray, less for the switches.

**G. Look into macros for links.** *"Is this really unused?"* `set_errored` isn't in the list anymore, and has an arrow "through `err_message!`". From the trick in point 12. Medium. Until then: don't call something unused if its name is in a macro's body. That part is small. Sure: yes, it's a wrong answer now.

**H. Who deals with the error.** *"If this fails, what does the user see?"* On a function that gives a `Result`: up through every `?`, and stop at who looks at it, crashes, or throws it away. The three kinds have their own color. From `syn` and the links. Medium. Can go wrong: `anyhow` and `Box<dyn Error>` mix all errors, so it's about the call, not about one kind of error. Sure: quite.

**I. The last map at once.** *"I only wanted to look something up."* The map from last time is there in under a second, with "checking" until rust-analyzer is ready. Nothing changed: it's right already. From a file with the map, each file's fingerprint, Cargo.lock and the version of rust-analyzer. Medium. Can go wrong: an old map that looks new. Sure: yes, but do A first, it may be enough.

**J. A step into a library.** *"What does `notified()` do?"* Rest on a library name: its first line and its comment. Click: its code in the small window, not on the map. From hover and the answers we drop today. Small to medium. Can go wrong: getting lost; one window, one way back. Sure: quite.

**K. What waits here.** *"Where can this stop, and what does it hold on to?"* A mark on every `.await`, a list on the function: "waits for: accept(), a pause". What's started with `spawn` gets its own kind of arrow. From tokens and `definition`. Small. A red mark for "holds a lock while it waits" from clippy: medium, because that needs a build. Sure: only for async projects.

## What to correct in round one

- [03](03_rust_tools_and_data.md) says the compiler's own view needs nightly. The text from `--emit=mir` works on stable. The programs around it still need nightly.
- [The overview](00_overview_and_comparison.md) lists "when a Mutex lets go" as not built. rust-analyzer has a hint for it, but it's wrong when it matters.
- README, "What it can't know": which code is switched off is known per piece, not only per file. And tokio's 24 to 29 s become 11 (see "Tried in Strata itself" at point 10).

## 4. Not worth it, and why

- **rust-analyzer's drop hints as they are.** Wrong for exactly the locks people are careful with.
- **Expanded macros on the map.** One `select!` is 160 lines.
- **Everything a library does on the map.** Each step finds more functions than the last.
- **MIR as a main source.** It knows the most, but it's text that can change with every Rust version, and it has no line numbers on stable.
- **Nightly for lifetimes.** One version per tool, and the project has to build with it.

## 5. What we couldn't confirm

- **Why switching off the checking helps so much.** That rust-analyzer checks every open file first is our conclusion, not something it says.
- **How often "what can this generic be" is wrong.** The results look right to us, but we didn't check them one by one against the code. A bare `S` left over means it isn't complete.
- **Which `.await` belongs to which "Suspend"** in the MIR text, when there are macros in between.
- `perf`, `samply`, `tracing`, RustOwl, Flowistry and Polonius: not run.
- gdb on a long or busy program: only tried on one short test.
- Coverage on macOS and Windows, and with a compiler from rustup.
- Everything ran on a fast computer with 32 threads. On a laptop all times are longer.

## The table

| What | From | Stable? | How complete | Time | How hard | Ran it? |
|---|---|---|---|---|---|---|
| All that can run at a trait call | LSP `implementation` | yes | complete, but defaults are missing | 0.1 s, ripgrep | small | yes |
| dyn or generic | LSP hover, `Self = ` | yes | complete | 0.7 s, ripgrep | small | yes |
| Real types of a generic | hover, followed through the callers | yes | 85 of 146 found something | 4 s, ripgrep | medium | yes |
| Types of variables | LSP `inlayHint` | yes | complete | 1.5 s, ripgrep | small | yes |
| Where it waits, what's started | tokens and `definition` | yes | complete | 0.02 s, mini-redis | small | yes |
| What's kept while waiting | `--emit=mir` | yes, but text without a promise | a bit too much | 11 s, then 0.3 s | medium | yes |
| Lock held over an `.await` | `cargo clippy` | yes | std locks and RefCell | 6–10 s, then 0.5 s | small | yes |
| Where something is dropped | LSP hints | yes | **wrong** after a move, nothing in async | 0.4 s | don't | yes |
| Code behind a macro | LSP `expandMacro` | yes | not the standard derives | at once, for one | small | yes |
| What's switched off, and why | LSP `diagnostic` | yes | complete, as far as we saw | 0.6 s, ripgrep | small | yes |
| Reading with other features | change the settings | yes | complete | 0.5–7 s, then the links | medium | yes |
| unsafe, and its comments | `syn` and the tokens | yes | complete; what a comment is worth, no tool knows | nothing extra | small | yes |
| What `?` turns an error into | `definition` on `?` | yes | complete | 0.03 s, ripgrep | small | yes |
| Who handles an error | `syn` and the links | yes | about 9 of 10 in the rough try | under 1 s | medium | yes |
| Borrows and moves | `--emit=mir` | yes, no lines | complete, hard to read | as above | big | partly |
| What a test ran | `instrument-coverage`, `llvm-cov` | yes | complete, per line | build 10 s, then 0.1–0.25 s | medium | yes |
| In which order | gdb | yes | complete until you stop counting | 0.5 s | medium | yes |
| Opening twice as fast | one setting | yes | – | 21–27 s → 9–12 s, tokio | a line | yes |
| Opening at once the second time | own file | yes | right if no file changed | under 1 s, worked out, not built | medium | the parts |
| Into libraries | same `definition` answers | yes | complete | one step: 1 to 3 s for all, nothing for one | small to medium | yes |
| Names in a macro's body | `expandMacro` and `didChange` | yes | one use per macro | 0.4 s for one | medium | yes |
| The condition around a call | `syn` | yes | not an earlier `return` | 0.25 s, ripgrep | small | yes |
| Who calls a closure | `syn` and `definition` | yes | 39 of 52 in the project | 0.13 s, ripgrep | medium | yes |
