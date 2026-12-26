# What people really need when they must understand Rust code fast

Collected on 25 and 26 December 2026. It goes on from files 05, 06 and 07 of round one and doesn't repeat them.

**How to read this**

- Every claim says what it rests on: **a study found** (with how many people), **a survey**, **a user says**, **the maker says**, **we counted**, **read the code**.
- "Abstract only" means exactly that. "Read in part" means the abstract, the numbers and the weak spots, not every page.
- "p" is the chance of seeing a difference this big by luck. Under .05 is usually called a real difference.
- arXiv papers can be put online before other scientists have checked them. Where it matters, it says so.
- Nothing about Strata was run for this file. What it does comes from its README and its source.

---

## 1. The short version

1. **People don't ask for a map. They ask "where do I start?", "who gets here?" and "which one really runs?"** On trackers, speed and setup get far more votes than understanding.
2. **Experienced people don't read a big project. They start from one small thing** (a bug, an error text, one command) and follow it. `main` is often a bad place to start.
3. **Filtering tests out of "who uses this"** is the most repeated navigation wish we found: 5 requests in 2 trackers. Strata has it.
4. **New since round one: people know less about code that AI wrote for them.** Four experiments point that way (35, 52, 54 and 15 people; the last found no gain, not a loss).
5. **AI explanations help you finish. They don't clearly help you understand,** and a vague one made people more sure than none, and less right than an exact one (86 people).
6. **What goes with understanding is doing something:** asking, checking, looking again after each change. Nobody has proven which tool causes it.
7. **Pictures of a change** are liked (12 people, a week, own projects). Nobody measured that they find more mistakes.
8. **The three gaps in Strata:** you can't choose *since when* something changed, nothing says what you have read already, and rules can't name a library.

---

## 2. What you hear when you listen: questions and complaints

### 2.1 rust-analyzer's tracker

We took the 1,000 open and 931 closed issues with the most reactions (GitHub's search gives at most 1,000 at a time), 25 December 2026. **We counted** all reactions, not only thumbs up.

**First, the honest part.** The top of the open list is not about understanding. It's [organize imports](https://github.com/rust-lang/rust-analyzer/issues/5131) (271), [keeping caches](https://github.com/rust-lang/rust-analyzer/issues/4712) (179), [a config file](https://github.com/rust-lang/rust-analyzer/issues/13529) (152) and [speed](https://github.com/rust-lang/rust-analyzer/issues/17491) (133). Of the 100 most wanted open issues, we found 6 about understanding code:

| Place among open issues | Wish | Reactions | Does Strata serve it? |
|---|---|---|---|
| 12 | Show a type by the short name it was written with ([#1666](https://github.com/rust-lang/rust-analyzer/issues/1666)) | 46 | not checked |
| 32 | A read-only view to *read* a project ([#8696](https://github.com/rust-lang/rust-analyzer/issues/8696)) | 16 | **yes**, this is what Strata is |
| 78 | "Without tests" should also leave out test modules ([#18573](https://github.com/rust-lang/rust-analyzer/issues/18573)) | 8 | **yes**, T |
| 84 | Show which traits a type has when you point at it ([#14661](https://github.com/rust-lang/rust-analyzer/issues/14661)) | 8 | **yes**, in the panel |
| 90 | Show `Send`, `Sync` and `Copy` on a type ([#14055](https://github.com/rust-lang/rust-analyzer/issues/14055)) | 7 | no |
| 93 | Only the places that *change* a field ([#16365](https://github.com/rust-lang/rust-analyzer/issues/16365)) | 7 | **yes** |

Just below: [finding your way in macros](https://github.com/rust-lang/rust-analyzer/issues/7890) (6), [lifetimes drawn](https://github.com/rust-lang/rust-analyzer/issues/12640) (6), [all `From` and `Into` of a type](https://github.com/rust-lang/rust-analyzer/issues/13394) (6, but 19 comments).

**Solved, so you see what people wanted enough to get built:** go to the function that runs, not the trait ([#4558](https://github.com/rust-lang/rust-analyzer/issues/4558), 91); follow [`include!`](https://github.com/rust-lang/rust-analyzer/issues/3767) (40); references [without tests](https://github.com/rust-lang/rust-analyzer/issues/14530) (7); [skip the generic step in between](https://github.com/rust-lang/rust-analyzer/issues/15315) (6); [from `.into()` to the `From` that does the work](https://github.com/rust-lang/rust-analyzer/issues/18316) (5).

**2025 and 2026:** 292 feature requests. The most wanted is [sharing one rust-analyzer between programs](https://github.com/rust-lang/rust-analyzer/issues/22765) (13). None about finding your way that we saw got more than 3.

**An old one still alive:** "find all places that write a field" ([#10376](https://github.com/rust-lang/rust-analyzer/issues/10376), 2021) was discussed again in December 2026. A proposal to put it under "go to implementations" got "Absolutely not" from another contributor. The wider wish, [follow a value back to where it was set](https://github.com/rust-lang/rust-analyzer/issues/18149), is open with no votes. So rust-analyzer has no command for it yet. Strata splits changing from reading in its panel (README).

### 2.2 RustRover's tracker

Round one didn't look here. **We counted** votes in [JetBrains' public tracker](https://youtrack.jetbrains.com/issues/RUST), sorted by votes. The top is web support (105) and debugging (88, 66, 50, 48). About understanding:

| Wish | Votes | State |
|---|---|---|
| **Call hierarchy**: who calls this, and who calls them ([RUST-7323](https://youtrack.jetbrains.com/issue/RUST-7323)) | 42, 6th of all | done |
| Size of a type ([RUST-9329](https://youtrack.jetbrains.com/issue/RUST-9329)) | 33 | open |
| **Leave tests out of "find usages"** ([RUST-4577](https://youtrack.jetbrains.com/issue/RUST-4577)) | 31 | open since 2019 |
| Show uses in tests apart ([RUST-4436](https://youtrack.jetbrains.com/issue/RUST-4436)) | 18 | done |
| **`.into()` should go to the right `From`** ([RUST-7514](https://youtrack.jetbrains.com/issue/RUST-7514)) | 18 | open |
| A type and all its `impl` blocks as one file ([RUST-18975](https://youtrack.jetbrains.com/issue/RUST-18975)) | 1 | open |
| Class diagrams ([RUST-11714](https://youtrack.jetbrains.com/issue/RUST-11714)) | **2** | open |

Look at the last line. People who may ask for anything hardly ask for diagrams.

### 2.3 The Rust forum

We read 9 threads. Likes and views are small, so these are voices, not numbers.

| Trouble | Who |
|---|---|
| A new project: "a bit laborious to quickly get the lay of the land", because one file holds many types and the `impl` blocks are spread out | [2023](https://users.rust-lang.org/t/best-practices-around-organising-code-bases/88694), 2,611 views |
| Structs that depend on each other in circles: "A calls B which calls back A through C". Wants a picture of that *inside* one crate, not between crates | [2025](https://users.rust-lang.org/t/visualize-rust-struct-call-graph-within-one-crate/125038), 771 views |
| Print the call graph of a workspace | [2020](https://users.rust-lang.org/t/is-it-possible-to-print-the-callgraph-of-a-cargo-workspace/50369), 5,518 views |
| Find every function that calls itself | [2022](https://users.rust-lang.org/t/how-to-find-all-recursive-calls-in-a-crate/75557); also [asked at rust-analyzer](https://github.com/rust-lang/rust-analyzer/issues/13298) |
| Macros: "how many times have I been lost when I was trying to find the definition of a method, only to find several layers of macros" (18 likes) | [2025](https://users.rust-lang.org/t/are-macros-unreadable-just-for-me/136373), 48 posts |
| After an async block: where does it go on? | [2022](https://users.rust-lang.org/t/soft-question-navigating-a-40k-loc-workspace/82629) |
| Reading a library past the entry point: "really hard to understand something after entry point" | [2025](https://users.rust-lang.org/t/learning-to-read-codebase/127096) |

One useful sentence from the maker of rust-analyzer: "Of the 0.5m lines of code, the most important 10k lines are those that were written first" ([2023](https://users.rust-lang.org/t/soft-question-scaling-codebase-50k-loc-500k-loc/104129), 11 likes). The rest often hangs on those. Only his experience, but it can be looked up with git.

### 2.4 Hacker News and Stack Overflow

Points say what people find worth reading, not what works.

| What | Points | Comments |
|---|---|---|
| [Git commands to run before reading any code](https://news.ycombinator.com/item?id=47687273), April 2026: what changes most, who built it, where bugs gather | 2,338 | 508 |
| [Comprehension debt](https://news.ycombinator.com/item?id=45423917), September 2025 | 532 | 338 |
| [Cognitive debt: when velocity exceeds comprehension](https://news.ycombinator.com/item?id=47196582), February 2026 | 507 | 223 |
| [Learn a codebase by building a visualizer](https://news.ycombinator.com/item?id=47085425), February 2026, on a **Rust** project | 244 | 46 |
| [How to join a team and learn a codebase](https://news.ycombinator.com/item?id=25789336) | 252 | 56 |

**What do people advise?** We took four "how do I get into a big codebase" threads ([1](https://news.ycombinator.com/item?id=16299125), [2](https://news.ycombinator.com/item?id=34540051), [3](https://news.ycombinator.com/item?id=25789336), [4](https://news.ycombinator.com/item?id=8263402)): 91 first-level comments by 91 people. **We counted by searching for words**, so it's rough. For the first two rows we also looked at each hit; the others are too high by an unknown amount.

| Advice | People |
|---|---|
| Fix a small bug, change something | 28 hits, about 15 really say it |
| Follow one path (from the screen, a command or an entry point) | 16 hits, about 12 really say it |
| Ask people | 16 |
| Read or write tests | 15 |
| Search the text · jump around in the editor | 14 · 14 |
| Run it, use it first | 13 |
| Draw, or look at a diagram | 11 |
| Debugger | 9 |
| Take notes | 9 |
| Data first: types, tables | 8 |
| Git history | 8 |

On Stack Overflow, the most voted answer to ["What's the best way to become familiar with a large codebase?"](https://stackoverflow.com/questions/215076/whats-the-best-way-to-become-familiar-with-a-large-codebase) (83 votes, 20,682 views) says the same: a small task, and step through the code (30). "Make a class diagram" got 7.
On Rust itself, people there ask how to *write* modules, macros and traits. The one big reading question is ["how do I see the expanded macro code"](https://stackoverflow.com/questions/28580386) (111 votes, 63,017 views).

**When someone launches a map**, the praise is quick and the doubt is the same each time: "I've never found auto-generated diagrams helpful yet. Code dependency graphs have existed for a generation now and I've just never seen one referenced by anyone" ([CodeViz launch](https://news.ycombinator.com/item?id=41394000), by a maker of another diagram tool). And at [Haystack](https://news.ycombinator.com/item?id=41648564): too much mouse, windows you must size yourself.

### 2.5 The Rust surveys and interviews

- **Editor support** is a big problem for 14.44 % in [2024](https://github.com/rust-lang/surveys/tree/main/surveys/2024-annual-survey/report) and 14.01 % in [2025](https://github.com/rust-lang/surveys/tree/main/surveys/2025/annual-survey/report). Another 39 % say it could be better, both years. So it isn't moving. Debugging is worse: 19.90 % in 2025.
- **No survey asks how people find their way in code.** We read the questions of the yearly surveys, and searched those of the 2025 contributor survey and the 2026 project member survey. That is a hole in the data, not a sign that nobody has the problem.
- **2026:** no results yet, and no announcement on the [Rust blog](https://blog.rust-lang.org/) up to 24 December 2026.
- **The vision interviews** (about 70 people) looked at why people take up Rust. The team says it [didn't try](https://blog.rust-lang.org/2025/12/03/lessons-learned-from-the-rust-vision-doc-process) to answer questions about the Rust project itself. Two things matter here. Async was "consistently something that many people had issues with" ([2026](https://blog.rust-lang.org/2026/03/20/rust-challenges)). And: "When you got Rust that's both async and generic and has lifetimes, then those types become so complicated that you basically have to be some sort of Rust god in order to even understand this code" ([2025](https://blog.rust-lang.org/2025/12/19/what-do-people-love-about-rust)). One engineer's words.

### 2.6 All of it, sorted by how often it comes up

| | Question | Heard in | How loud |
|---|---|---|---|
| 1 | Where do I start? | 4 HN threads, Stack Overflow, forum, blogs | very |
| 2 | Who gets here, and who calls them? | RustRover 42, forum 5,518 views, studies in 05 | very |
| 3 | The same, without the tests | RustRover 31 and 18, rust-analyzer 8 and 7 | loud |
| 4 | Which code really runs? (trait, generic, `.into()`) | rust-analyzer 91, 6, 5, RustRover 18 | loud |
| 5 | What does this macro make? | Stack Overflow 111, forum 48 posts, rust-analyzer 6 | loud |
| 6 | I didn't write this and I don't get it (AI) | HN 532 and 507 points, the studies below | loud, and new |
| 7 | Everything about this type in one place | forum 2023, rust-analyzer 8, RustRover 1 | medium |
| 8 | Who changes this? | rust-analyzer 7 and 2, studies in 05 | quiet on trackers, loud in studies |
| 9 | What happens after the `await`? | forum, interviews | medium, few details |
| 10 | What goes in circles? | forum twice, rust-analyzer 1 | quiet |

---

## 3. How experienced people start, in their own words

| Step | Their words | Who |
|---|---|---|
| **Don't ask how it all works. Ask one thing** | "don't go into the project asking the high-level question 'how does this work?' No, you want to start by figuring out something specific" | [jcranmer, 2023](https://news.ycombinator.com/item?id=34542509) |
| **Not at `main`** | "I find starting at main to be almost always completely unhelpful … One starting point I find particularly useful is a bug report" | [Jimmy Miller, February 2026](https://jimmyhmiller.com/learn-codebase-visualizer), on Turbopack: Rust, 54 crates |
| **From a piece of text** | "I searched the repository for a unique part of the error text", which led to the message file and from there to the code | [first change to the Rust compiler](https://kivooeo.github.io/blog/first-part-of-contibuting/) |
| **Up from there** | "Reading Rust code is easy with rust-analyzer, and the show call hierarchy is particularly useful" | [Yukang, compiler contributor](https://rustmagazine.org/issue-1/contribute-to-rustc/) |
| **Print, don't step** | "Logging and reading code is more useful than gdb … it is easy to get lost in the specifics with gdb" | the same |
| **From the outside in, then the data** | find the calls to the system or a library, walk back up, then "approach the codebase top down by studying the data structures themselves" | [Jeremy Ong, 2023](https://www.jeremyong.com/game%20engines/2023/01/25/grokking-big-unfamiliar-codebases/) |
| **Something next to it, and copy** | started with game controllers, a side topic, "to get familiar with the main Servo codebase". "Looking at existing examples in the codebase of the things I was trying to do got me the rest of the way there" | [a Servo contributor, 2024](https://servo.org/blog/2024/11/12/behind-the-code-msub2/) |
| **With someone who knows it** | "I learned a lot about the codebase by listening to and pairing with Zed employees" | [a Zed developer](https://zed.dev/blog/hired-through-github-part-2) |
| **Why is it like this? Git** | "track down the exact revision that added that code, and then go spelunking in code review or bug tracker history" | [jcranmer](https://news.ycombinator.com/item?id=34542509) |
| **When that fails, make it visible** | He couldn't break and step, because Turbopack is "a rather advanced system involving async Rust". So he recorded what really happened and drew it | Jimmy Miller |

What these have in common (*our reading*): one question, one spot, then outwards. A map of everything is what you want **after** the first spot, to see where you are. Miller's story also shows the limit: his answer was in what *happened while it ran*, and no map of the code has that.

---

## 4. What big projects write for newcomers

We read them on 25 December 2026.

| Project | What it gives |
|---|---|
| [rust-analyzer, architecture](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/architecture.md) | the best one: what goes in and out, where to enter, each crate in a few lines, and 26 marked "Architecture Invariant" (something that must always hold) |
| [Rust compiler guide](https://github.com/rust-lang/rustc-dev-guide/blob/main/src/overview.md) | the way of one program through all stages, in order, then [which crate leans on which](https://github.com/rust-lang/rustc-dev-guide/blob/main/src/compiler-src.md) and **why** it's split so |
| [Servo](https://github.com/servo/book/blob/main/src/design-documentation/architecture.md) | a drawing of **threads and processes**, not of folders, and one line per folder |
| [Zed](https://zed.dev/docs/development) | 13 crates, one line each, and a [glossary](https://github.com/zed-industries/zed/blob/main/docs/src/development/glossary.md) |
| [tokio](https://github.com/tokio-rs/tokio/blob/master/docs/contributing/README.md) | how to send a change. We found no page about how the code is built |
| [bevy](https://bevy.org/learn/contribute/introduction/) | goals and habits. On the pages we opened, nothing about the shape of the code |
| ripgrep | a [guide for users](https://github.com/BurntSushi/ripgrep/blob/master/GUIDE.md). Its [contributing page](https://github.com/BurntSushi/ripgrep/blob/master/CONTRIBUTING.md) is now only about AI |

**What can be made from the code, and what can't**

| What the guide says | From the code? |
|---|---|
| Which folders there are, who uses whom | **yes**. Strata does this |
| One line on what each is for | only if someone wrote it. Strata reads `//!` and `Cargo.toml` |
| Where to enter | **mostly**: `main`, tests, examples, what's public. Not *which one is a good start*: rust-analyzer says its `main` "front-loads a lot of complexity, so it's fine to just skim through it", and points to another file |
| The few types that matter | **a guess**, from how often they're used and held |
| Threads, and who sends messages to whom | hardly. Channels connect places that never call each other |
| The order of the stages | hardly. In the compiler, "queries" break the direct links on purpose |
| **What must never happen** | not to *find*, but often to **check** |
| Why it's split like this | **no** |
| What words mean here | **no**. Zed asks itself in that very file if the list could come from its doc comments |

**We sorted rust-analyzer's 26 rules** by hand. About 7 are "this part may not know about that one", which a program can check. Example: "`rust-analyzer` is the only crate that knows about LSP and JSON". But at least 4 of those 7 are about a **library** or the standard library (JSON, file paths, reading files). Strata's `never` only knows the project's own folders (**read the code**: `check_rules` in `src/map.rs`). The other 19 are about meaning ("parsing never fails", "the server is stateless"). Someone has to write those down.

**New since 2025: rules about AI.** ripgrep, Zed, bevy and Servo each have one. Zed won't merge "LLM-generated work the author doesn't understand" ([rules](https://github.com/zed-industries/zed/blob/main/CONTRIBUTING.md)). So "do you understand your own change?" is now something a contributor must be able to answer.

---

## 5. New studies, 2023 to 2026

### 5.1 Do you understand code that AI wrote for you?

| Study | People | Compared | Found | Weak spots, and who paid |
|---|---|---|---|---|
| [Oertel, Klünder, Hebig, November 2026](https://arxiv.org/abs/2611.24216) | 35: students, university staff, developers | finding planted mistakes in code you wrote, code you made with a chat, and code you never saw | seconds per mistake: **32.5 own, 41.6 with AI, 87.2 unknown**. Own against AI: p=.043. Much reliance and little effort: clearly worse | small Java tasks, right afterwards. No funding found in the text |
| [Shen, Tamkin, January 2026](https://arxiv.org/abs/2601.20245) | 52, paid crowd workers who program | learning a new Python library, with or without AI, then a test | AI group **4.15 points lower out of 27** (p=.01), and **not** clearly faster (p=.39) | one hour, one library. Made at a company that sells AI, so the result goes against its own interest |
| [Balepur and others, July 2026](https://arxiv.org/abs/2607.26375) | 54 computer science students | a website with an agent that edits, or a chat where you write | agent: first task much better (d=1.4), **understanding much worse** (p<.002, d>0.8). Extending it later without the agent: no clear difference (p=.45) | students; partly graded by an AI. Paid by the US science fund |
| [Qiao and others, November 2025](https://arxiv.org/abs/2511.02922) | 15 graduate students | adding features to an old project, with and without Copilot | tests passed up 71 %, **understanding the same** (p=.59) | tiny. Everybody did "without" first |
| [Borg and others, July 2025](https://arxiv.org/abs/2507.00788) | 151, 95 % professionals | *other* people going on with code made with or without AI | **no difference** in time or quality | planned in public beforehand. The first author works for a company that sells code checks; part Swedish public money |

"d" is the size of a difference: 0.2 is small, 0.8 is large.

**Read together:** the code itself isn't harder for the next person (Borg). What's missing is what the *author* would have learned by writing it (the other four). For one person whose project is written by AI, that is the whole problem: you are the author, and you know it like a visitor.
Don't stretch it. Code from AI was still understood twice as fast as unknown code, and all tasks were small. **None of these followed anyone through months on a growing project.**

One more, about speed and not about understanding: 16 experienced open-source developers did 246 tasks in projects they knew for 5 years on average. With AI they were **19 % slower, and believed they were 20 % faster** ([METR 2025](https://arxiv.org/abs/2507.09089), numbers from the abstract). How it feels is a poor measure.

### 5.2 Do explanations by AI help?

| Study | People | Found |
|---|---|---|
| [Nam and others, 2024](https://arxiv.org/abs/2307.08177), with Google | 32 | explanations inside the editor, against web search: 0.47 more steps done (p<.01). **Time and understanding: no clear difference** |
| [Kaufman and others, July 2026](https://arxiv.org/abs/2607.08885), US science fund | 86, two thirds professionals | right statements about code recognised in 74 % of cases, **wrong ones in 49 %**, equally sure both times. An explanation didn't help (p>.1). A **vague one: less right than an exact one** (p=.037) **and more sure than none** (p=.005) |
| [Gao and others, July 2026](https://arxiv.org/abs/2607.24601) | 34 | AI review with a full explanation was trusted most (3.99 of 5). It didn't make people faster |
| [Balfroid and others, July 2026](https://arxiv.org/abs/2607.26987), Belgian public money | 26 developers | tours written by AI models that run on your own computer: people disliked text that repeats the code, and missed steps. A crash trace alone **often lacked steps they needed**. An AI judging the tours wasn't reliable |
| [LACY, 2026](https://arxiv.org/abs/2603.25391), with the company Beko | 7, of which 5 learners | quiz: **83 % after a tour made with an expert, 57 % after one by AI alone**. Far too few people to be sure |
| [Shen, Tamkin](https://arxiv.org/abs/2601.20245), inside the AI group | 26, split by behaviour | those who asked "why" or had the code explained: 65 to 86 %. Those who let it write or fix: 24 to 39 %. Groups of 2 to 7, and nobody was assigned to one |

**So:** no study here shows that an explanation by itself makes people understand more. People who *ask* do better, but maybe better people ask. A smooth, half-right text is the dangerous kind. Strata's rule of never guessing without saying so fits this well.

### 5.3 What goes with understanding, and what helped

- **Looking again after each change.** The better half of 15 students went from writing to viewing 4.7 times more often (p=.001). They may simply be better students. ([Qiao](https://arxiv.org/abs/2511.02922))
- **Steps between the wish and the code.** Pseudocode at several levels, that you can open and change: **56 % against 9 %** right answers about one's own program (p=.005). ([CodeZoom, 2025](https://arxiv.org/abs/2510.06452)). Strong numbers, but: master's students, the makers' own tool, 16 of the 26 people, two questions each, and the questions were added halfway. It's about zooming *while making*, not about a map.
- **A graph next to the agent.** Correction to file 05 on [Vibe-GUIDE](https://arxiv.org/abs/2609.23859) (16 people): "relations better, places worse" is a pattern in the points. The paper's own ranges for both include zero, so it may be luck. Those with the graph also trusted the agent less and kept their pace, while those without got slower.
- **Tours by hand.** 15 people, 7 with a tour: it helped them find their way ([Taylor, Clarke 2022](https://arxiv.org/abs/2607.26987), second-hand, from Balfroid).
- **Making the tour yourself.** Margaret-Anne Storey, who made SHriMP (file 05), built [Cognitive Tours](https://arxiv.org/abs/2611.08456) in 2026: people write the tour, AI only looks for stale stops, *because writing it is what teaches you*. She says herself it's "not a validated claim (yet)".

### 5.4 Reviewing big changes made by AI

- **People don't catch it.** 88 people worked about five hours with an agent that secretly did something bad: **83 (94 %) didn't notice**. With a warning system, it still worked in 9 of 16. Reasons: hardly looking at the code, a good cover story, too much trust. ([2026](https://arxiv.org/abs/2606.05647), paid by Coefficient Giving, a fund that cares about AI safety)
- **Knowing it's AI makes people look longer, not better.** 32 professionals with eye tracking: up to 60 % more time on code *labelled* as AI, but no more thorough. 14 of 32 used the prompt to check against. ([2026](https://arxiv.org/abs/2606.26505), Swedish and EU money)
- **Order matters.** 106 people: 64 % lower odds of finding one of two planted mistakes when its file came last instead of first. For the other mistake, no effect. GitHub sorts by the alphabet. ([2022](https://arxiv.org/abs/2208.04259)) File 05 said nothing was found on this.
- **Good reviewers build context first**, then read, and compare with what they expected (10 people, 25 real reviews, [2025](https://arxiv.org/abs/2503.21455), abstract only).
- **A picture of what changed in the structure.** [Rasoi, November 2026](https://arxiv.org/abs/2611.16293): 12 developers, one week, their own projects, no comparison group. 11 of 12 said they better saw how parts connect, and 11 how a change fits in. One found a changed part "it shouldn't have ever been changed". Trust in themselves grew more than trust in the agent. And they wanted **not more detail, but the detail for their question**: "what impact would that have on everything else?" Opinions only.
- **How big is the pile?** Agent changes on GitHub are merged several times faster, and 40.1 % were looked at only by the person who started the agent, against 21.5 % for people's own (figures from other papers, quoted in [this one, 2026](https://arxiv.org/abs/2607.07980)). The same paper warns that such trends turn around when you count differently.
- **The mood:** 48 % trust AI "when I can easily verify the output" ([Stack Overflow 2026](https://survey.stackoverflow.co/2026/ai), about 14,000 answers to that question). A [review of 76 blog posts](https://arxiv.org/abs/2610.37888) says this lack of understanding builds up unseen "behind working code and passing tests".

---

## 6. The needs, ranked

**Strength** = how sure it is that people have this need, and whether a fix was ever shown to work. The order is our judgement. "Serves" comes from the README and the source.

| # | Need | Need proven? | Fix proven? | Can a map with exact links do it? | Strata today |
|---|---|---|---|---|---|
| 1 | **What does this change touch, and is something in it that shouldn't be?** | **strong**: top questions in 05, plus 5.4 | weak: opinions of 12 | yes, for the structure | **half**: old and new lines, what's gone, what it can affect. Only since the last commit, or the last commit itself |
| 2 | **Who gets here, from where?** | **strong**: 05, RustRover 42 votes | medium: 12 people, makers' tool | **yes, best at this** | **serves**: U, W, "It can start at" |
| 3 | **Where do I start?** | **strong**: most said, but by voice | none | half: it can offer places, not choose | **half**: search in the text and U fit how experts do it. No list of ways in |
| 4 | **I don't know my own code any more** | **strong** that it happens (4 experiments) | weak | half: it can show, but only doing makes it stick | **half**: a live map, notes, tours. Doesn't know what you've read |
| 5 | **Why is it like this?** | **strong**: 05 | none | **no**. Only point to it | **half**: comments, your notes, "Commits that wrote it" |
| 6 | **Which code really runs?** | **strong**: 91 votes and more | none | mostly; `dyn` stays "one of these" | **half**: not checked for `.into()` and generics |
| 7 | **Who changes this?** | medium: studies yes, trackers quiet | none on its own | **yes** | **serves**, and rust-analyzer doesn't |
| 8 | **The same without tests** | medium: 5 requests | none needed | **yes** | **serves**: T, "Tests that reach it" |
| 9 | **Everything about a type in one place** | medium | none | **yes** | **serves**: "And in other places" |
| 10 | **What does this macro make?** | medium | none | half | **half**: derives are listed. The code a macro makes isn't shown |
| 11 | **What may never happen here?** | medium: every good guide has it | none | yes, for "may not use" | **half**: folders only, no libraries |
| 12 | **What happened when it ran?** Async, threads, values | medium: interviews, Miller, debugging surveys | none looked at | **no** | **doesn't**, and says so |
| 13 | **What do the words mean here?** | weak: Zed, Servo | none | no | half: your notes |
| 14 | **What goes in circles?** | weak: 3 voices | none | **yes** | half: folders that use each other, not types |

**What a map can't do, whatever you build:** choose your question, tell you why, know what ran, or learn for you.

---

## 7. Ideas for Strata

### 7.1 Since when? And what haven't I read?
- **Question:** "The agent worked all evening and made nine commits. What's different, and which of it haven't I looked at?"
- **You see:** on the front page, "Changed since the last commit" becomes a button with a choice: last commit, since `main`, since a commit, **since I last looked**. Each changed function has an open circle. Press a key when you understand it and it fills. Change it again and it opens again. On top: "14 of 31 read".
- **Order:** never the alphabet. What others lean on most first, or callers before what they call.
- **Data:** git. `src/changes.rs` compares with `HEAD` only (**read the code**), so another starting point is a small change. What you've read: a list of fingerprints of the code, next to your notes.
- **Hard:** small for the choice, medium for the rest.
- **What can go wrong:** clicking circles without reading. CodeScape has "I've read this" and nobody measured it.
- **How sure:** the need strongly, the fix weakly. Still the best fit with everything in part 5.

### 7.2 What changed in the shape
- **Question:** "Did it stay inside the cart, or did it also touch payment?"
- **You see:** with "changed" on, new arrows between folders are green, lost ones are dashed and red. A short list: "`cart` now uses `payment`, 2 lines", "`Order` has a new member", "`Cart::add` can crash now". Click a line to go there.
- **Data:** two maps. The easy way: keep the last map at each commit while Strata is open. The complete way: read the old commit in a folder of its own, which costs a second full read.
- **Hard:** medium the easy way, big the complete way.
- **What can go wrong:** moved or renamed code looks lost and new. Bevy would need 12 GB twice.
- **How sure:** medium for the wish (Rasoi, 12 people), nothing measured.

### 7.3 Rules that know libraries
- **Question:** "Is it still true that only `storage` touches the disk?"
- **You see:** in your notes, `never shop -> std::fs = the shop doesn't touch files` or `only storage -> sqlx = one place for the database`. A broken one is red on the front page, with the line.
- **Data:** rust-analyzer already answers with the library's file for each name. Strata throws those answers away today (**read the code**: `src/links.rs`, the line that ends in `// a library`). They'd have to be kept, at least as "this line uses sqlx". The standard library needs more: from the file to `std::fs`.
- **Hard:** medium.
- **What can go wrong:** a library handed on under another name. A use through a third library isn't seen; say so.
- **How sure:** medium. At least 4 of 7 checkable rules in the best guide need it. For AI-written code, a rule is also a question you only have to answer once.

### 7.4 Paste an error
- **Question:** "It crashed. How did we get here?"
- **You see:** paste a crash trace into the search. Strata makes the strip out of it: one card per step in your own code, library steps folded into "3 steps in tokio". Between two steps that don't touch, it shows the way it knows.
- **Data:** the file and line in the trace.
- **Hard:** small.
- **What can go wrong:** the code changed since the crash. Async traces are full of library steps. And 26 developers said traces alone miss steps, which is why the filled gap matters.
- **How sure:** medium. Starting from an error is what experts say they do. No test.

### 7.5 Keep this way as a tour
- **Question:** "I finally get how paying works. How do I still know it in March?"
- **You see:** a button on the strip, "keep as a tour". You get the stops, and an empty line at each for your own sentence. Strata puts it in your notes and says when a stop is gone.
- **Data:** the strip that's already there.
- **Hard:** small.
- **What can go wrong:** left empty, it's worth nothing. **Don't fill the lines with AI**: writing them is the part that may teach you.
- **How sure:** low to medium: 15 people for hand-made tours, an expert's opinion for the rest.

### 7.6 Ways in
- **Question:** "I've never seen this project. Where do I click first?"
- **You see:** on the front page: "Start here": each `main`, the examples, the public functions, the 5 types most others hold, and "the oldest code that's still here". With "or paste a text you saw on the screen".
- **Data:** what Strata has, plus git for the age.
- **Hard:** small. File 06 already had "ways in" as an idea. We didn't see it on the front page (**read the code**).
- **What can go wrong:** the most used type can be a boring one, like an error or an id.
- **How sure:** the question strongly, this answer weakly.

### 7.7 Check `.into()`, `?` and `parse()`
- **Question:** "What does `.into()` do here?" 18 and 5 people asked for it.
- **You see:** a click on `.into()` goes to your own `From`, not to the standard library.
- **Data:** rust-analyzer does this since January 2025. Strata asks it the same question for every method (`textDocument/definition`, **read the code**), so `.into()` may already work. **Try it first.** `?` also turns one error into another, but Strata never asks about it: it isn't in the list `OPERATORS` in `src/links.rs`.
- **Hard:** small. **How sure:** high that it's asked.

---

## 8. Not worth it, and why

- **AI text on each box.** No gain in understanding in two studies (32 and 86 people), and a vague one does harm.
- **A quiz about your own code.** Fits the studies on paper, but only 5 learners tried one, inside a bigger tool. "What haven't I read" is the calmer version.
- **Class diagrams.** 2 votes in RustRover, 7 on Stack Overflow.
- **A list of files that change most.** 2,338 points, but it says where trouble *was*, for a team. In a project where an agent changes everything, it lights up everything. We found no study that it helps to understand.
- **Recording what happens while it runs.** A real need (Miller, async). But it's another program, and it breaks "Strata only reads". Better: say clearly where the map ends.
- **Size of a type, `Send` and `Sync`.** 33 and 7 votes, but for people making things fast or fixing a compile error. The editor is the place.
- **Trying to be the place to start for everyone.** Experts start from their own question. Search has to be great before any start page is.

---

## 9. What we couldn't confirm

- **r/rust is missing again.** Reddit refused the page (403), two public copies didn't answer, and a web search on 26 December gave no r/rust thread. So everything here leans to GitHub, Hacker News and the forum.
- **Hacker News numbers** are words we searched for, not comments we sorted one by one.
- **Which 7 of the 26 rules** a program can check is one reading, by hand.
- **No study on finding your way in Rust**, still. None of the new ones uses Rust. The Rust stories are single people.
- **No study over months**, and none about one person with their own AI-written project.
- **Read in part, not every page:** all studies in part 5. Abstract only: the 10 reviewers (2503.21455). Second-hand: Taylor and Clarke 2022.
- **Funding:** where none is named, we didn't find it in the text. That isn't the same as "nobody paid".
- **rust-analyzer:** issues below the 1,000 most liked open ones weren't seen.
- **Strata:** not run. Open: `.into()`, generics and short type names.
- **Newcomer stories from 2025 and 2026** for bevy, Servo and Zed: one search, and none that tells how the person found their way in the code. The two we quote are from 2024 or have no date.
- **Two forum threads** about Rust and AI ([1](https://users.rust-lang.org/t/142939), [2](https://users.rust-lang.org/t/137759)) were seen but not read.
