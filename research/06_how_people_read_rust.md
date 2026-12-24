# How people read Rust code, and what stays hard

Collected on 24 December 2026. The question: what should a zoomable map of a Rust project show?

**How to read this**

- Every claim says what it rests on. Nearly all pages were opened and read. Where only part was read, it says so.
- **Strong**: a study or a big survey, about this exact thing. **Medium**: a study about something close by, or several independent voices. **Weak**: one person, one thread, one issue.
- *Our reading* marks what we conclude ourselves. No source says it.
- General studies about reading code are in [05](05_what_helps_people_understand_code.md). They are not repeated here.

## The short version

1. **No study was found that watches people find their way through a Rust project.** Studies of Rust look at learning it, at compiler errors, at `unsafe` and at bugs. How people *navigate* comes from blogs, forums and issues.
2. Those voices agree on two things. Read **signatures before bodies**. Follow **the state** (who makes it, who changes it) as much as the calls.
3. The best-proven trouble spot that a map can help with is **hidden change**: a function takes `&self`, looks harmless, and still changes something through a `Mutex`, an atomic or a `RefCell`. Close behind: a lock that stays held longer than the code seems to say.
4. The most wanted navigation fix in rust-analyzer was: take me to **the impl that runs**, not to the trait. For generics and `dyn` this can't always be known.
5. The borrow checker is hard for beginners. Experienced people stop complaining about it. So a map should show *facts about ownership* (who holds this, who changes it), not teach the rules.

---

## 1. What people do when they open a Rust project

| Step | Who says so | Weight |
|---|---|---|
| **Be a user and build it first**, then trace one feature from the outside in, without understanding it yet. Then learn from the innermost part up | [Hashimoto 2022](https://mitchellh.com/writing/contributing-to-complex-projects), about any language | one expert |
| **`Cargo.toml`**, above all `[features]`: it matters and is "often" documented nowhere else | [mbrubeck, forum 2021](https://users.rust-lang.org/t/learning-a-library/56157) | one expert |
| Manifest, then `lib.rs` or `main.rs`, then every `pub` item, then tests | [an online handbook](https://lavkushry.github.io/The-Rust-Mastery-Handbook/part-08/chapter-46-entering-an-unfamiliar-rust-repo.html) | one author, unknown experience |
| **Look for the "main" object**: a handful of types that the rest is built around. Click through its methods to see what they touch | [Michael-F-Bryan, same thread](https://users.rust-lang.org/t/learning-a-library/56157) | one person |
| **Examples**: run one, change it | [thread 2021](https://users.rust-lang.org/t/learning-a-library/56157), [thread 2025](https://users.rust-lang.org/t/learning-to-read-codebase/127096) | two people |
| Small library: **straight to the source** | [matklad, same 2021 thread](https://users.rust-lang.org/t/learning-a-library/56157) | one expert |
| **`cargo doc --open`** for the shape: it puts all impls of a type on one page. Text search for the rest | [H2CO3, forum 2023](https://users.rust-lang.org/t/best-practices-around-organising-code-bases/88694) | one person |
| **Follow the control flow** from `main`, and separately **stare at the state**: find the key types and fields, then every place that creates or changes them. Mostly ignore the order of the text | [matklad 2025](https://matklad.github.io/2025/09/04/look-for-bugs.html) | one expert, says it finds bugs |
| Search for the fixed part of an **error message**, walk from there | [binarycat, forum 2025](https://users.rust-lang.org/t/learning-to-read-codebase/127096) | one person |

- Reading source is common: 63.0 % of those who used learning material read the source of crates. Third after documentation (86.1 %) and books (84.7 %). [State of Rust 2025, report](https://raw.githubusercontent.com/rust-lang/surveys/main/surveys/2025/annual-survey/report/annual-survey-2025-report.pdf), 7,385 answers to that question. It doesn't say *how* they read. People who answer such surveys are keen users.
- Knowing where things are is what sets a core developer apart. matklad's estimate: a patch takes 2x longer in a project you don't know, but finding *where* to make it takes 10x longer. A map of the code should answer "where's the thing that does X?" and "what does this thing do?". It should also say what is **deliberately absent**, because that is hard to see in code. ([ARCHITECTURE.md, 2021](https://matklad.github.io/2021/02/06/ARCHITECTURE.md.html). The numbers are his feeling, not measured.)

*Our reading:* there are two roads, and people switch between them: along the calls, and around the state. A map should offer both from the same place.

---

## 2. What is hard about Rust in particular

| Topic | Evidence | Weight |
|---|---|---|
| **Change behind `&self`** | see 2.1 | **strong** for bugs, not tested for reading |
| **How long a lock is held** | see 2.1 | **strong** for bugs |
| **Lifetimes** | 85.1 % at least sometimes confused, against 52.4 % for ownership (101 people, [Zhu 2022](https://par.nsf.gov/servlets/purl/10321050)). 61.4 % call them tricky or very difficult ([survey 2020](https://blog.rust-lang.org/2020/12/16/rust-survey-2020/), 8,323 answers) | **strong**, mostly about writing |
| **Ownership, borrowing** | hard for nearly every beginner, but experts "don't really complain" anymore (about 70 interviews, [2026](https://blog.rust-lang.org/2026/03/20/rust-challenges), see the note below) | **strong** for learners, weak for experts |
| **Which impl runs** | see 2.2 | medium |
| **Traits and generics as a topic** | 22 of 101 named them hard, 26 the type system, 25 async, 12 macros, when asked what else is hard besides ownership and lifetimes ([Zhu 2022](https://par.nsf.gov/servlets/purl/10321050)) | medium |
| **Macros** | in the top three challenges at Google, next to ownership and async ([2023](https://opensource.googleblog.com/2023/06/rust-fact-vs-fiction-5-insights-from-googles-rust-journey-2022.html), over 1,000 developers; no percentages given). A long [forum thread](https://users.rust-lang.org/t/are-macros-unreadable-just-for-me/136373): lost while looking for a method that a macro had made | medium |
| **Async** | in the interviews, Google's top three and Zhu's list | medium |
| **Impls spread out** | see 2.3 | weak |
| **How public is `pub`?** | see 2.3 | medium |
| **`?` and where errors start** | see 2.4 | weak |
| **Closures given to a library** | nothing found that measures it | none |
| **Enums and `match`** | nothing found that says they are hard to read, or that readers start there | none |

**Note on the 2026 interviews.** The first version of that post was withdrawn because of how it was written. The author stands by the findings but calls the new text a personal and "much more biased" comment. No counts are given.

**Rust isn't only harder.** At Google more than half of those asked found Rust code "incredibly easy to review" ([2023](https://opensource.googleblog.com/2023/06/rust-fact-vs-fiction-5-insights-from-googles-rust-journey-2022.html)). The post admits that many were early fans.

### 2.1 Hidden change and hidden unlocks

The best evidence here. [Qin and others 2020](https://cseweb.ucsd.edu/~yiying/RustStudy-PLDI20.pdf) read 170 real bugs by hand, from big Rust projects and libraries.

- **13 bugs** came from misusing "interior mutability": the function changes a value, but from the outside it looks as if it doesn't. All 13 were about threads. The paper asks that such functions be **told apart from functions that really change nothing**.
- **59 bugs** were programs that got stuck. 38 of them waited for a `Mutex` or `RwLock`, and 30 of those locked the same thing twice.
- The reason is special to Rust: nobody writes "unlock". It happens when a value goes away, and in `match x.lock()...` that is only after the whole `match`. The paper suggests that editors should **show where the hidden unlock is**.
- A person hit exactly this in 2026: [forum](https://users.rust-lang.org/t/why-is-the-mutex-lock-held-for-the-entire-match-statement/138230).
- Weakness: it's about bugs that were made, not about readers. Bugs are from before 2020. Since the 2024 edition `if let` lets go before `else`; `match` still holds on ([edition guide](https://doc.rust-lang.org/stable/edition-guide/rust-2024/temporary-if-let-scope.html)).

Students building things with shared, changing data (`Rc<RefCell<..>>`) took about 12 hours. With a garbage collector, 4 ([Coblenz 2021](https://arxiv.org/pdf/2110.01098v1), 428 students). That's writing, not reading.

### 2.2 Which impl runs?

- "Go to definition on `5.to_string()` should go to the implementation": **91 votes**, 10th of all rust-analyzer issues when sorted by reactions. Solved since. ([#4558](https://github.com/rust-lang/rust-analyzer/issues/4558)) The same complaint on the [forum, 2020](https://users.rust-lang.org/t/how-to-navigate-to-implementation-of-and-enable-auto-completion-for-methods-from-traits-with-rust-analyser/50356).
- Still open by nature: calls through a generic don't show up as callers of one impl. The maintainers' answer: "we can't know whether they actually call this method or another one". Closed, won't do. ([#19358](https://github.com/rust-lang/rust-analyzer/issues/19358))
- A method can come from a trait that is only imported, so a text search finds nothing ([Bendersky 2022](https://eli.thegreenplace.net/2022/rust-extension-traits-greppability-and-ides/)). He adds that a good editor makes this a non-issue.
- Showing *why* a trait does or doesn't fit helps: with a visual tool, people found 84 % of faults, without it 38 %, and 3.3 times faster (25 people, [Argus 2025](https://arxiv.org/pdf/2504.18704v1.pdf), makers' own tool). This is about compile errors, not navigation.

### 2.3 Where is everything of this type, and who may use it?

- A Java developer on the [forum, 2023](https://users.rust-lang.org/t/best-practices-around-organising-code-bases/88694): one file holds many types, impls are spread over files, so it's hard to see everything a struct can do. One answer was that code grouped by feature is *better*, and that `cargo doc` gives the other view.
- Another wants to jump to "impl this trait for this type" and uses a text search with a pattern ([2022](https://users.rust-lang.org/t/intellij-jump-to-impl-trait-for-struct-enum/83148)).
- **`pub` tells you less than you hope.** To know how public something is, you must walk up the modules looking for re-exports. ([RFC 2126, 2017](https://rust-lang.github.io/rfcs/2126-path-clarity.html), which also quotes people from the 2016 and 2017 surveys who found modules confusing. How many is not said.)

### 2.4 Errors

- `?` was criticised in 2016 for hiding a `return` in the middle of a line ([thread](https://internals.rust-lang.org/t/the-operator-will-be-harmful-to-rust/3882); others disagreed at once).
- What people miss in practice is **where the error began**: kernel developers discussed this in 2024, about a driver with some 200 `?` ([LWN](https://lwn.net/Articles/990489/)). One of them stores a trace inside the error for that.
- No study found on how people follow errors in Rust.

### 2.5 Async

- Someone with 40,000 lines of their own code: at the end of an async block there's no way to ask "what wakes up because of this?", so the trail ends ([forum 2022](https://users.rust-lang.org/t/soft-question-navigating-a-40k-loc-workspace/82629)). They also lose their train of thought after a few jumps.
- Every `.await` is a place where the function can stop for good. One team tracked broken data back to it ([2025](https://itnext.io/the-hidden-control-flow-some-insights-on-an-async-cancellation-problem-in-rust-c2605b47e8b0)). The async working group collected [similar stories](https://rust-lang.github.io/wg-async/vision/submitted_stories/status_quo/barbara_gets_burned_by_select.html).

---

## 3. What they use, and what they miss

### Signatures do a lot of the work

- "Most of the code is in method bodies, but most important code is in function signatures." matklad wants **bodies folded by default**, open only for the function you came for ([2024](https://matklad.github.io/2024/10/14/missing-ide-feature.html)). Others asked for the same view on the forum in [2021](https://users.rust-lang.org/t/see-all-impl-fn-type-signatures-w-o-seeing-body/63880) and [2022](https://users.rust-lang.org/t/soft-question-in-intellij-is-there-a-way-to-have-fold-open-up-just-the-top-most-level-of-everything-in-the-file/82830).
- Klabnik pays more attention to signatures and less to bodies when sorting something out ([Rust's Golden Rule](https://steveklabnik.com/writing/rusts-golden-rule)). The compiler does the same: it checks callers against the signature only.
- **How much does a signature really tell?** [Crichton and others 2022](https://arxiv.org/pdf/2111.13662) had a program work out what influences what, once from signatures alone and once with all bodies. In 10 big crates the answer was the same in **94 %** of cases. Ignoring `mut` made it worse in 39 % of cases. The blind spot they name: `Arc<Mutex<..>>`. This measures code, not people.

### Requests in rust-analyzer

Votes on 24 December 2026. Few votes doesn't mean little need: most people never open an issue.

| Request | Votes | State |
|---|---|---|
| Jump to the impl, not the trait ([#4558](https://github.com/rust-lang/rust-analyzer/issues/4558)) | 91 | done |
| Show a type by the alias it was written with ([#1666](https://github.com/rust-lang/rust-analyzer/issues/1666)) | 46 | open |
| A read-only view of a whole project, with links and maybe folded bodies ([#8696](https://github.com/rust-lang/rust-analyzer/issues/8696), by matklad) | 10 | open |
| Navigate inside macros ([#7890](https://github.com/rust-lang/rust-analyzer/issues/7890)) | 6 | open |
| **Find only the places that write a field or borrow it to change it** ([#10376](https://github.com/rust-lang/rust-analyzer/issues/10376)). matklad: sort uses into *made, changed, read, docs* | 2 | open |
| **Where is this type made?** ([#2549](https://github.com/rust-lang/rust-analyzer/issues/2549)). matklad: "one of the most useful questions" | 2 | done, by a trick few will find |
| **Which types contain this type?** ([#19987](https://github.com/rust-lang/rust-analyzer/issues/19987), by a maintainer) | 1 | open |
| `pub` things nobody uses ([#20940](https://github.com/rust-lang/rust-analyzer/issues/20940)) | 1 | closed, "too slow" |
| Don't count derived traits as "implementations" ([#20016](https://github.com/rust-lang/rust-analyzer/issues/20016)) | 1 | closed; a maintainer disagreed |

### What tools already offer

- rust-analyzer can mark, inside code, variables that are used up by a call, things that change, and `?` as control flow ([manual](https://rust-analyzer.github.io/book/features.html)). It also has a call hierarchy and a picture of the crates.
- 14.01 % call weak editor support a big problem, 38.91 % say it could be better. Slow compiling (27.29 %) and debugging (19.90 %) hurt more. ([State of Rust 2025, report](https://raw.githubusercontent.com/rust-lang/surveys/main/surveys/2025/annual-survey/report/annual-survey-2025-report.pdf), 6,653 answers.) It doesn't say what is weak.
- Over half of 2,300 people don't currently use a debugger for Rust ([2026](https://blog.rust-lang.org/2026/09/07/rust-debugging-survey-2026-results/)). *Our reading:* so more has to be understood by reading.
- Pictures of ownership: 93 % of students found RustViz helpful or very helpful (313 enrolled, C++ background, own opinion, [2022](https://web.eecs.umich.edu/~comar/rustviz-vlhcc22.pdf)). The Rust book's new chapter with such pictures raised scores from 48 to 57 % (342 readers, [2023](https://cs.brown.edu/~sk/Publications/Papers/Published/cgk-grounded-model-rust-ownership/paper.pdf)), but the text changed too. Both are about a few lines of code, not a project.

---

## 4. The one-screen summary

**No source describes the picture experts have in their head.** These cards are *our reading*, put together from sections 1 to 3. The last column says what each line leans on.

| Card | Line | Leans on |
|---|---|---|
| **Type** | One sentence: what it's for | ARCHITECTURE.md |
| | What it's made of, and how it has each part: owns, shares, borrows, many, maybe | nothing direct |
| | **What contains it** | #19987 |
| | **Who makes it**, and is there one way in or many | #2549, matklad 2025 |
| | What changes it: `&mut self` functions, and separately "**changes inside, though it says `&self`**" | Qin, #10376 |
| | All its functions as signatures, from every impl block, grouped by trait. Derived traits on one small line | forum 2023, #20016 |
| **Function** | Signature in words: reads, changes or uses up each thing it gets; what it gives back | Crichton, matklad, Klabnik |
| | What it changes that the signature does **not** say: locks, cells, globals, files | Qin, Crichton's blind spot |
| | How it can stop: passes an error on, crashes, waits (`.await`), waits for a lock | LWN, async stories |
| | Who calls it, what it calls | see 05 |
| **Trait** | What a type must write, and what it gets for free | nothing direct |
| | **Who has it**, own types first | #4558, forum 2022 |
| | How it's called: always a known type, or picked while running (`dyn`), and where | #19358 |
| **Module** | One sentence, and what it must **never** do | ARCHITECTURE.md |
| | Its few main types | forum 2021 |
| | **What others really use from it**, against what merely says `pub` | RFC 2126, #20940 |
| | What it leans on | see 05 |
| **Project** | Ways in: `main`, examples, tests, public functions of `lib.rs`. Features that switch code on or off | section 1 |

---

## 5. What this means for the map

"Has it" comes from looking at the source on 24 December 2026, while it was being worked on. Nothing was run.

| # | Idea | Need | Proof | In Strata? |
|---|---|---|---|---|
| 1 | **Signature distance.** Between "boxes with names" and "all the code", a zoom step with every signature readable and every body folded. Fly to a function: only that one opens | high | several experts agree, Crichton's 94 % | partly: the signature is in its data |
| 2 | **Mark hidden change.** A third sign besides "reads" and "changes": `&self`, but changes inside. On the function, and passed up to its callers | high | **the best here** | half: knows "may change" for each use, but calls every `&self` function "only looks at" its type. **That can be wrong** |
| 3 | **State view.** For a type or member: made here, changed here, read here, in that order | high | matklad twice, #10376, the 83-minute hunt in 05 | yes |
| 4 | **Honest trait arrows.** One known impl: arrow goes there. Several possible: a fan of dashed arrows to all of them, "one of these 4" | high | 91 votes, #19358 | has the impls of a trait; check that a call shows them as "one of" |
| 5 | **Held by.** Which types contain this one, up to the one that owns everything | medium | #19987, "main object" | being built |
| 6 | **Lock stretch.** In the code, a bar beside the lines where a lock is held. Warn if the same lock can be taken again inside | medium, high with threads | Qin asks for exactly this | no |
| 7 | **What a folder really shows.** On its edge: the things others use. `pub` that nobody outside uses: grey | medium | RFC 2126, #20940 | in the panel, not on the map |
| 8 | **Ways in.** `main`, tests, examples and callbacks from libraries drawn as doors, so the map says where to start | medium | section 1, all of them single voices | callbacks need a note by hand |
| 9 | **Where errors begin.** From a `?`, walk down to the places that make the error, and up to the one that handles it | medium | weak | marks `?` and crashes, not the walk |
| 10 | **Say when a macro made it.** Code from a macro or derive gets a mark, and the way back to the macro line | low to medium | Google, forum, #7890 | derives are listed |

**Not worth it, says the evidence**

- **Lifetimes drawn on the map.** Hard, yes, but inside a function and mostly while writing. That belongs in the editor.
- **Teaching ownership rules.** That trouble fades with experience.
- **A picture of all crates.** Exists already, and gets unreadable with many libraries ([forum 2021](https://users.rust-lang.org/t/rust-dependencies-graph-for-understanding-large-codebase/67965)).

---

## 6. Not found, and weak spots

- No study of navigation in Rust, no eye-tracking on ordinary Rust code, no test of any map of a Rust project.
- No evidence that people have trouble reading enums, `match`, closures or callbacks. That may only mean nobody asked.
- Reddit refused to load. A few searches on Hacker News gave nothing useful. So r/rust is missing here.
- [Abtahi and Dietz 2020](https://collaborate.princeton.edu/en/publications/learning-rust-how-experienced-programmers-leverage-resources-to-l/), on how experienced programmers learn Rust: the page would not open, so nothing here rests on it.
- **Fewer voices than it seems.** matklad started rust-analyzer and is quoted often. Four of the forum threads (2021 to 2022: signatures, folding, impl search, 40,000 lines) were started by the same account.
- Most numbers are about learning or writing Rust. That the same things are hard to *read* is likely, not shown.

## Sources

**Studies**
- Qin, Chen, Yu, Song, Zhang 2020, *Understanding Memory and Thread Safety Practices and Issues in Real-World Rust Programs*: https://cseweb.ucsd.edu/~yiying/RustStudy-PLDI20.pdf
- Zhu and others 2022, *Learning and Programming Challenges of Rust*: https://par.nsf.gov/servlets/purl/10321050
- Crichton, Patrignani, Agrawala, Hanrahan 2022, *Modular Information Flow through Ownership*: https://arxiv.org/pdf/2111.13662
- Crichton, Gray, Krishnamurthi 2023, *A Grounded Conceptual Model for Ownership Types in Rust*: https://cs.brown.edu/~sk/Publications/Papers/Published/cgk-grounded-model-rust-ownership/paper.pdf
- Gray, Crichton, Krishnamurthi 2025, *An Interactive Debugger for Rust Trait Errors*: https://arxiv.org/pdf/2504.18704v1.pdf
- Coblenz, Mazurek, Hicks 2021, *Does the Bronze Garbage Collector Make Rust Easier to Use?*: https://arxiv.org/pdf/2110.01098v1
- RustViz 2022: https://web.eecs.umich.edu/~comar/rustviz-vlhcc22.pdf
- Read in part, not used for a claim: Fulton and others 2021 (16 interviews, 178 answers), https://par.nsf.gov//servlets/purl/10357735

**Surveys and interviews**: State of Rust 2020 and 2025, debugging survey 2026, "What we heard about Rust's challenges" 2026, Google 2023. Linked above.

**Blogs, forum threads, issues**: linked where they are used.
