# Iris

[github.com/HonestArchitector/Iris](https://github.com/HonestArchitector/Iris), looked at on 25 December 2026, at commit `07e2b1a`.

How to read this: **[code]** = read in its source. **[maker]** = what its documents say. **[picture]** = seen in its own screenshots.
**It was not run**, so there are no measurements of how fast or how right it is. Where a number was counted by us, it says so.

## The short version

1. **It's a different kind of tool.** Strata helps you read code. Iris gives you numbers and warnings about code: scores, rules, patterns, circles.
2. **It never shows code on its map.** You click and your editor opens.
3. **For Rust it guesses.** It matches names; it doesn't ask rust-analyzer or the compiler. A call through a member, like `self.db.set()`, gets no link at all.
4. **It's days old**: public since 20 December 2026, version 0.1.0, no stars, no users we could find. Its private history is longer: decisions in its log go back to November.
5. **Its best ideas aren't about drawing.** They're about honesty (say how sure you are, and why) and about change (what's new in the structure since the main branch).
6. **Worth taking:** the change in *structure* between two versions, "how sure is this?" on everything that isn't looked up, async warnings done properly, and lines folded into one that you can open.
7. **Not worth taking:** scores from 0 to 100, guessing the architecture from names, the matrix, class diagrams.

---

## What it is

An extension for VS Code, a command line program for build servers, and a small server that answers AI assistants. Nine languages: C#, Go, TypeScript, JavaScript, Python, Java, Kotlin, Ruby and Rust. [maker]

Every language has its own reader. All of them write the same kind of file, and everything you see is made from that file. The Rust reader is about 7,500 lines of Rust, tests included. [code]

It belongs to [All In Eye](https://github.com/HonestArchitector/All-In-Eye), by the same maker, public since 22 December 2026: a map of running services and what they send each other. [maker]

### What you can look at

| View | What it shows | Our judgment |
|---|---|---|
| Architecture | Boxes like View, Controller, Model, with files inside, and red dashed lines for arrows that go the wrong way | Clean and calm. But see "Guessing the architecture" below |
| Dependency graph | Dots in layers, starting points on top, four kinds of lines | Readable with 8 dots. Dots don't say what's in them |
| Type zones | A file's types, sorted into Contracts, Data, Functions, Neighbours | Tidy, but it's a sorted list. Lines are hidden until you ask |
| Matrix | 65 rows by 65 columns, a number where one uses the other | In its own screenshot nearly every cell is empty, and you must read sideways names |
| Class diagram | Types with their members, and who holds whom | The most useful one for reading. Strata has this inside the map, with code |
| Scores | Six numbers from 0 to 100, and what pulled them down | See "Scores" below |

All from its own screenshots. [picture]

---

## How it finds links in Rust

This decides how far you can trust the pictures, so we read it closely (`analyzers/rust/src/graph.rs` and `parser.rs`).

It reads each file with `syn`, collects names, and then tries, in order: the same name in the same module; a name that *ends* the same; and at last **any thing in the project with that name, if there's only one**. [code, `resolve_symbol`]

| Code | What Iris makes of it | Strata |
|---|---|---|
| `Cart::new()` | a link to `Cart`, not to `new` | a link to `new` |
| `cart.add(x)`, and `cart` has a type written next to it, or comes from `Cart::new()` | a link to `Cart`, not to `add` | a link to `add` |
| `cart.add(x)`, and `cart` came from another function | nothing | a link to `add` |
| `self.cart.add(x)` | nothing | a link to `add` |
| `shop.open()?.add(x)` | nothing | a link to `add` |
| code inside `select!`, `println!`, `assert!` | nothing: it doesn't look inside macros | links where rust-analyzer can see in |
| `Error`, `Path`, `Hash`, `Duration` as names of your own types | taken for the standard library's | the right one |

How much is that? **We counted** the shapes of all method calls in two projects, tests included, with a rough text search:

| | mini-redis | ripgrep |
|---|---|---|
| `name.f()`: found only when the type is easy to see | 46 % | 46 % |
| `a.b.f()`: never found | 27 % | 10 % |
| `chain().f()`: never found | 15 % | 36 % |
| `self.f()`: handled apart | 4 % | 5 % |
| other shapes | 8 % | 2 % |

So **at least 4 in 10 method calls can't be linked by Iris**. Many of those go to the standard library, where a missing link does no harm. How many important ones are lost, we don't know.

What follows from it: a missing link makes every number behind it too small. "Changing this affects 3 things" can be 12. Iris says that its results are guesses, but it doesn't say which links it failed to find.

---

## Its rules

65 rules, 35 of them for Rust. [code] Many were written for classes, like "god class" and "depth of inheritance". Rust has no inheritance between types, so those say little there.

**The async rules are the interesting ones**, because Rust programmers do have that problem:

| Rule | What it looks for | In Rust |
|---|---|---|
| CON001 | something that blocks inside async code | It marks **every** `.lock()` in async code. tokio's own `Mutex` is made for that, so those warnings are wrong. [code, `visit_expr_method_call`] It can't tell the two apart, because it doesn't know types |
| CON002 | a task that's started and forgotten | `tokio::spawn` whose answer nobody keeps |
| CON003 | waiting one by one in a loop, or holding a lock while waiting | The idea is right. But every `let x = something.read()` counts as a lock, a file too, because it goes by the name `lock`, `read` or `write`. [code, `expr_contains_lock_call`] |
| CON004 | shared things that can change, without protection | Rust's compiler already forbids most of it |

With rust-analyzer's types the first and third would be *right* and not a guess. That's a real chance for Strata, see file 12.

---

## Scores

The main number is an average of averages: circles, size, how many things a type uses, how many warnings per thousand lines. [code, `spec/score.md`]

The makers are careful. Their decision D-021 says: numbers, no verdicts. No grades, no pass or fail. That's better than most.

But the number still can't be used for much. In their own screenshot the project has 68.8. Is that good? What would you do differently at 75? The list under it ("this function has 818 lines") is what helps, and you don't need the score for that.

Our first round already found no proof that charts about code size help anyone understand code (file 05). **Iris gives no reason to change our mind.**

---

## Guessing the architecture

Iris knows six patterns: layers, onion, hexagonal, model-view-controller, plugins, pipeline. It looks for words in names. A file called `handler` is a Controller; `parse` is step 2 of a pipeline. When no word fits, it looks at who uses whom. The pattern that fits best wins. [code, `extension/src/core/architecture.ts`]

Its own screenshot shows what's wrong with that. It says "MVC / MVVM, fit 100 %, high confidence", and the **tests** are in the box "View". [picture]

This looks sure and isn't. It goes against "looked up, never guessed". Strata's `never` rules do the useful half: you say what may not use what, and a broken rule turns red.

---

## What it does better than Strata

1. **It compares two versions, on a build server too.** It keeps a picture of the main branch, compares, and writes on the pull request: new circles, circles that are gone, new things that very much depends on. Strata only compares with the last commit.
2. **It says how sure it is**, on each finding, and why.
3. **Lines folded into one.** Several lines between the same two boxes become one with a number. Click, and it opens in place. (D-064)
4. **Starting points on top.** Things nobody uses but that use others sit in the first row, with a ring. (D-070)
5. **You can switch one warning off** with a comment next to the code. Strata shouldn't do that in your code, but a line in the notes could.
6. **AI assistants can ask it.** Twelve questions, like "who depends on this?". Whether that helps is in file 14.
7. **It writes down why.** About 80 short decision documents, each with what was *not* chosen. That's a good habit for any project.

## What it does worse

- No code on the map. No way from A to B. No list of who changes a member. Not in its README, and nothing like it seen in the parts we read.
- Links that are guessed, see above.
- Too much at once: 65 rules, six scores, six patterns, several views and nine languages, by one maker, in version 0.1.0. Round one's lesson was that this is what ended Sourcetrail.

---

## What to take over

| Idea | Why | How hard |
|---|---|---|
| **What changed in the structure**, between any two versions: new arrows between folders, new circles, broken rules, things that suddenly many depend on | A text comparison doesn't show it at all | medium, part of "compare with any commit" |
| **Async warnings with real types**: a normal `Mutex` held while waiting | It's a known Rust mistake. Iris can only guess, we could look it up | medium |
| **"Sure" and "may"** as two looks of one line, wherever Strata shows something that's only possible | Strata has a few of those already: calls through a trait, cells that may change | small |
| **Start points in a place of their own** | "Where does it start?" is everybody's first question | small |

## Not worth taking

- **Scores.** You can't act on them.
- **Guessing patterns from names.** Wrong with a straight face.
- **The matrix.** With 65 files it's almost only empty cells. Circles are the one thing it shows well, and Strata lists those.
- **Class diagrams.** The map already has types with members, and code too.
- **Eight more languages.** One language, done right, is why Strata's links are better.

## What we couldn't confirm

- How it feels, how fast it is, and how many links are right in practice. It wasn't run.
- Whether "35 rules for Rust" all work. We read the ones above, not all.
- How the async rules do on real projects. That `lock` is marked without looking at its type is certain, how often that happens isn't.
- The maker's documents about decisions and plans are in Russian. We read a part.
