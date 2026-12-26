# RustRover, read closely

Looked up on 26 December 2026. Newest version then: 2026.3.3. Nobody here ran it.

Marks: **[source]** we read the code. **[help]** JetBrains' manual. **[tracker]** their public issue list. **[claim]** a marketing or release post. **[user]** what one person wrote.

## The short version

1. **RustRover can move code between files and folders. rust-analyzer can't.** That is the biggest difference between the two. The wish at rust-analyzer is from 2019 and has 104 reactions, still open ([#2178](https://github.com/rust-lang/rust-analyzer/issues/2178)). A map where you drag a box would fill the biggest hole in free Rust tooling.
2. **The recipe is public.** The old open plugin (MIT) contains the whole move, step by step. Section 1 explains it.
3. **Even RustRover isn't "zero hassle".** Delete a file and its `mod` line stays. There is no safe delete for Rust at all. A function can't be moved to a `mod { }` inside a file.
4. **Refactorings that compile can still be wrong.** December 2026 brought about 20 new reports of RustRover refactorings giving broken code or, worse, code that runs differently.
5. **Its borrow picture is small**: one blue line, only after an error. Showing it all the time, before anything goes wrong, is an open wish.
6. **Loved for refactoring, disliked for weight.** Users say this again and again.

---

## 1. Moving and renaming: how it really works

RustRover is closed. Its ancestor, the open plugin `intellij-rust`, is public under the MIT licence and stopped in 2023. The issue tracker shows that RustRover still uses the same pieces: a RustRover report from October 2026 names the class `RsMoveTopLevelItemsDialog` ([RUST-21188](https://youtrack.jetbrains.com/issue/RUST-21188)). So the method below is what the open code does **[source]**, and very likely what RustRover does, with later fixes we can't see.

### 1.1 The order of work

From [RsMoveCommonProcessor.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/refactoring/move/common/RsMoveCommonProcessor.kt):

1. **Find everything that points at the moved thing**, in the whole project.
2. **Work out the new path for each one, before touching a file.** Each gets two answers: a path that is allowed to be used there, and a fallback in case no allowed path exists.
3. **Look for conflicts.** Still nothing written.
4. Show the conflicts. The user stops, looks, or goes on anyway (then the fallback path is written).
5. Move the text or the file, and the `mod` line.
6. Repair the paths **inside** the moved code (it now lives elsewhere, so `super::` means something else).
7. Repair the paths **outside** that point at it.
8. Add imports for traits, so `x.method()` still works in the new place.
9. Clean up `use` lines in the files it touched.

This order is the most useful thing in this whole file. "First compute every change, then show it, then write it all as one step" is what makes a move safe.

### 1.2 What it does with each part

| Part | What happens |
|---|---|
| `mod foo;` | taken out of the old parent and put into the new one, after the last `mod` line, or else after the last `use` ([RsMoveFilesOrDirectoriesProcessor.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/refactoring/move/RsMoveFilesOrDirectoriesProcessor.kt)) |
| `foo.rs` with a folder `foo/` | they move together, whichever of the two you grab |
| `use a::{x, y}` | the moved name is taken out of the group and gets its own `use` line |
| The style of a path | kept: `foo()` stays `foo()` plus an import, `mod1::foo()` becomes `mod2::foo()`. A function called from its old home gets `mod2::foo()`, because that is the Rust habit ([RsMoveRetargetReferencesProcessor.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/refactoring/move/common/RsMoveRetargetReferencesProcessor.kt)) |
| A name that already exists there | it writes a longer path instead of importing a second `foo` |
| Private items | made `pub` if someone outside the new place needs them. **Plain `pub`, not `pub(crate)`**: the code says `crateRestricted = false` |
| `pub(in some::path)` | widened to the nearest shared parent; plain `pub` when moving to another crate |
| `impl` blocks | offered along with their struct, enum or trait, if they sit in the same module ([RsMoveTopLevelItemsHandler.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/refactoring/move/RsMoveTopLevelItemsHandler.kt)) |
| Moving to a file that doesn't exist | the file and its folders are created and the `mod` line is added. If that fails, all of it is taken back |
| Moving to another crate | `crate::x` becomes `that_crate::x` and the other way round. It checks that an `impl` stays legal (orphan rules). We found nothing that adds the new dependency to `Cargo.toml` |

### 1.3 What the conflict window can say

From [RsMoveConflictsDetector.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/refactoring/move/common/RsMoveConflictsDetector.kt):

- "*A* uses *B* which will be inaccessible after move": for paths, private fields, private methods, struct literals and patterns.
- "Inherent implementation should be moved together with *struct*."
- "Orphan rules check failed for trait implementation after move."

The help page describes the window: **Refactor Anyway**, or **Open in Find Window** to look at each one first ([help](https://www.jetbrains.com/help/rust/refactoring-source-code.html)). In the preview you can take single changes out.

One known hole, written in the code itself: private fields and methods are only checked for users in the *old module*, "because to check all references we should find them, and it would be very slow".

### 1.4 What it refuses or gets wrong

Refused by the open code when moving files **[source]**: 2015-edition crates, files with `#[path = ...]`, crate roots, files not in the module tree, files with two `mod` lines, and picking files from two different parents at once.

Still open in RustRover **[tracker]**, checked 26 December 2026:

| Problem | Issue |
|---|---|
| A function can only be moved to a *file*, not to a `mod b { }` inside a file. JetBrains notes "three more" feedback messages asking for it since 2024 | [RUST-21188](https://youtrack.jetbrains.com/issue/RUST-21188) |
| Moving into a folder with no `mod.rs`: it doesn't make one, it only warns that the file will drop out of the module tree. A user: "Just moving a file to a new directory is a tedious multi-step process" | [RUST-5577](https://youtrack.jetbrains.com/issue/RUST-5577), 2020 |
| Moving `foo.rs` into `foo/`: `mod foo;` vanishes from `main.rs` and lands in the wrong file | [RUST-15596](https://youtrack.jetbrains.com/issue/RUST-15596), 2024 |
| **Deleting a file leaves its `mod` line behind** | [RUST-8613](https://youtrack.jetbrains.com/issue/RUST-8613), 2022 |
| Pasting a file into a folder doesn't add the `mod` line | [RUST-18947](https://youtrack.jetbrains.com/issue/RUST-18947) |
| After a move, `use amber::x` is written where it had to be `use crate::x` | [RUST-17253](https://youtrack.jetbrains.com/issue/RUST-17253) |
| Wrong path if the target crate is used by two projects | [RUST-21376](https://youtrack.jetbrains.com/issue/RUST-21376) |
| A warning about something that isn't a problem | [RUST-19859](https://youtrack.jetbrains.com/issue/RUST-19859) |
| Something else moves `repo.rs` to `repo/mod.rs` on disk, and RustRover loses the module until the project is reopened | [RUST-21598](https://youtrack.jetbrains.com/issue/RUST-21598), Nov 2026 |

So even the best one is **not zero hassle**. The gaps are the daily things: delete, paste, a new folder, a move done by another program.

### 1.5 `foo.rs` or `foo/mod.rs`

Two actions: **Promote Module to Directory** (`foo.rs` to `foo/mod.rs`) and **Downgrade Module to File** ([JetBrains' tips page, December 2025](https://www.jetbrains.com/pages/rr-advent-calendar-2025/)). Downgrade works only if `mod.rs` is alone in its folder **[source]** ([RsDowngradeModuleToFile.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/refactoring/RsDowngradeModuleToFile.kt)). It always writes `mod.rs`; keeping `foo.rs` next to a folder `foo/` is an open wish ([RUST-15693](https://youtrack.jetbrains.com/issue/RUST-15693)).

People also dislike that `foo.rs` and `foo/` sit apart in the file tree. "Show `foo.rs` as the folder" has 12 votes and is open ([RUST-7086](https://youtrack.jetbrains.com/issue/RUST-7086)). **A map has this solved for free: one box.**

### 1.6 Rename

What it does well:

- Rename a trait's method and every `impl` of it changes too, whichever one you started from **[source]** ([RsRenameProcessor.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/refactoring/RsRenameProcessor.kt)).
- `Point { x }` becomes `Point { x: new }` when it must, and `x: x` shrinks back to `x` **[source]**.
- Renaming a module renames `foo.rs` and the folder `foo/` together **[source]**.
- Renaming inside macro calls works by looking through the expansion back to the text you wrote **[source]**.
- **Just type the new name over the old one**, and the editor offers to change the rest ("suggested refactoring") **[source]** ([RsSuggestedRefactoringAvailability.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/refactoring/suggested/RsSuggestedRefactoringAvailability.kt)). The same for changed parameters.
- **Rename Cargo Package** since 2025.2: `Cargo.toml` and all uses. Not if another `Cargo.toml` names the crate ([what's new 2025.2](https://www.jetbrains.com/rust/whatsnew/2025-2/)).

What still goes wrong **[tracker]**, all open:

| Problem | Issue |
|---|---|
| **It can change what the program does, silently.** Rename `value1` to `x` where a closure already has an `x`: the result compiles and prints 4, not 12 | [RUST-21938](https://youtrack.jetbrains.com/issue/RUST-21938), Dec 2026 |
| Rename a method to a name a trait also has: calls quietly go to the other one | [RUST-21937](https://youtrack.jetbrains.com/issue/RUST-21937), Dec 2026 |
| A macro used inside another macro isn't renamed | [RUST-18734](https://youtrack.jetbrains.com/issue/RUST-18734) |
| Not every use of an enum variant in patterns is renamed | [RUST-18022](https://youtrack.jetbrains.com/issue/RUST-18022) |
| Names in comments and strings: the small checkbox does nothing. The longer dialog works | [RUST-20237](https://youtrack.jetbrains.com/issue/RUST-20237) |
| Uses through `use Foo as Bar` are missed by Find Usages | [RUST-19939](https://youtrack.jetbrains.com/issue/RUST-19939), being fixed |

The first two are the lesson. `cargo check` stays green, so "it still compiles" doesn't prove a rename was right. **The real check: does every name still point to the same thing as before?** That can be asked before and after, by machine.

---

### 1.7 The same things in rust-analyzer

Strata talks to rust-analyzer, so this decides how much we must build. Read in its source, version of 25 December 2026 **[source]**.

| | RustRover | rust-analyzer |
|---|---|---|
| Rename a name everywhere | yes | yes |
| Warn when a new name for a variable would change the meaning | **not always**, see 1.6 | **yes**: "This rename will change the program's meaning", for local variables ([rename.rs](https://github.com/rust-lang/rust-analyzer/blob/master/crates/ide-db/src/rename.rs)). We didn't try the example from 1.6 |
| Rename a file or folder in place | yes | yes |
| **Move a file to another folder** | yes | **no.** The code says "Limit to single-level moves for now" and does nothing ([request.rs](https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/src/handlers/request.rs)). Wish: [#8872](https://github.com/rust-lang/rust-analyzer/issues/8872), 14 reactions |
| **Move a function or type to another file** | yes | **no** ([#2178](https://github.com/rust-lang/rust-analyzer/issues/2178)) |
| `foo.rs` to `foo/mod.rs` and back | yes | yes (`move_to_mod_rs`, `move_from_mod_rs`) |
| `mod x { }` to its own file | yes | yes (`move_module_to_file`) |
| Pull code out into a new `mod { }` | ? | yes (`extract_module`) |
| Change signature (add, reorder, rename parameters) | yes, one dialog | only small steps, such as removing an unused parameter |
| Safe delete | **no** ([RUST-20509](https://youtrack.jetbrains.com/issue/RUST-20509)) | we found none in its list of actions |

Its maker wrote in 2019 why it's missing: IntelliJ lets you cut, paste and drag "everywhere, and things magically work. We can't have that with LSP I think" ([#2178](https://github.com/rust-lang/rust-analyzer/issues/2178)). LSP is the language editors use to talk to it. **Strata has its own window, so that limit doesn't apply.**

---

## 2. The other refactorings

All of these are in the open plugin's source ([folder](https://github.com/intellij-rust/intellij-rust/tree/master/src/main/kotlin/org/rust/ide/refactoring)) **[source]**. JetBrains' current help has only one general page about refactoring and doesn't list the Rust ones, so for RustRover itself we rely on the tracker and release posts.

| Refactoring | Notes |
|---|---|
| Extract function | the most used, and the most reported as broken |
| Extract variable, constant, parameter | |
| Extract trait | pick methods, get a trait and its `impl` |
| Extract struct fields | several fields become their own struct |
| Extract enum variant | a variant becomes its own struct |
| Inline function, variable, constant, type alias | here or everywhere |
| Change signature | also by just editing the signature. Can't handle `self` yet ([RUST-17743](https://youtrack.jetbrains.com/issue/RUST-17743)) |
| Tuple struct to named fields and back | all uses follow |
| Generate constructor, getter, setter, missing trait members | |

**Not there:** safe delete, moving a function into an `impl` ([RUST-7862](https://youtrack.jetbrains.com/issue/RUST-7862)), changing a struct's fields the way you change a signature ([RUST-18267](https://youtrack.jetbrains.com/issue/RUST-18267)).

**How reliable?** We counted the tracker on 26 December 2026: 366 issues ever under "Refactoring", 191 still open. In December 2026 alone about 20 came in, each with a small program that goes wrong. Some of them:

- Extract variable swaps the order in which two arguments run ([RUST-21943](https://youtrack.jetbrains.com/issue/RUST-21943)).
- Extract variable runs an assignment that `&&` would have skipped ([RUST-21927](https://youtrack.jetbrains.com/issue/RUST-21927)). rust-analyzer had the same bug, reported and closed the same month ([#23888](https://github.com/rust-lang/rust-analyzer/issues/23888)).
- Inline variable calls a constructor twice ([RUST-21944](https://youtrack.jetbrains.com/issue/RUST-21944)).
- Extract function writes a signature that doesn't compile ([RUST-21916](https://youtrack.jetbrains.com/issue/RUST-21916), [RUST-21947](https://youtrack.jetbrains.com/issue/RUST-21947)).

Most were still marked "submitted", so JetBrains may not have confirmed each one.

---

## 3. Everything else it does for Rust

### Writing
- Completion, also inside macro calls and doc examples, for crates you haven't added yet, and with the `use` line added for you ([help](https://www.jetbrains.com/help/rust/rust-autocomplete-code.html)).
- Paste code and the missing `use` lines come along. It also offers to add missing crates to `Cargo.toml` (same page).
- Moved-out variables are marked right in the completion list ([2025.1](https://www.jetbrains.com/rust/whatsnew/2025-1/)).
- **Postfix**: type `x.if`, `x.match`, `x.let`, `x.dbg`, `x.ok`, `x.some`, `x.for` and it wraps `x`. 27 are listed in the open plugin ([source](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/template/postfix/RsPostfixTemplateProvider.kt)). You can add your own ([help](https://www.jetbrains.com/help/rust/postfix-code-completion.html)).
- Paste JSON, get structs ([tips](https://www.jetbrains.com/pages/rr-advent-calendar-2025/)).
- New module: type a name, choose file or folder, and public or private; the `mod` line is written ([2025.2](https://www.jetbrains.com/rust/whatsnew/2025-2/), [2026.1](https://blog.jetbrains.com/rust/2026/03/30/whats-new-in-rustrover-2026-1/)). Or type `mod foo;` and let it make the file.
- Completes whole lines with a small model on your machine ([2024.2](https://www.jetbrains.com/rust/whatsnew/2024-2/)).

### Checks and small fixes
- About 180 own checks, plus 21 lints and 9 for `Cargo.toml` ([list](https://www.jetbrains.com/help/inspectopedia/Rust.html)), and `cargo check` or Clippy in the background ([help](https://www.jetbrains.com/help/rust/rust-external-linters.html)).
- Small rewrites on Alt+Enter: `if let` to `match` and back, `unwrap()` to `?` with the return type fixed, fill in the match arms, turn an `if` around, add a turbofish, create a function from a call that doesn't exist yet ([tips](https://www.jetbrains.com/pages/rr-advent-calendar-2025/), [source](https://github.com/intellij-rust/intellij-rust/tree/master/src/main/kotlin/org/rust/ide/intentions)).
- A clearer picture of two types that don't match ([2025.2](https://www.jetbrains.com/rust/whatsnew/2025-2/)).

### Finding your way
- **Search Everywhere**, Shift twice: files, types, functions, settings, commands and git in one box, with a preview ([help](https://www.jetbrains.com/help/rust/searching-everywhere.html)).
- Go to definition, implementation, the trait's version. Back and forward. **Last place you edited** ([help](https://www.jetbrains.com/help/rust/navigating-through-the-source-code.html)). Recent files and places.
- **Find Usages by kind.** The open plugin has 17 kinds: impl, type reference, function call, method call, "init struct", "init field", use and so on ([source](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/search/RsUsageTypeProvider.kt)). A user tried it on `Option`: 10,235 landed in "type reference", which "is plain useless", and "what the hell is *dot expr*?" ([RUST-9477](https://youtrack.jetbrains.com/issue/RUST-9477)). **Kinds must be words people think in, not the parser's words.**
- Leaving tests out: the most wanted thing here, 31 votes, open since 2019 ([RUST-4577](https://youtrack.jetbrains.com/issue/RUST-4577)).
- Structure of a file, and call hierarchy since 2026.1 ([help](https://www.jetbrains.com/help/rust/viewing-structure-and-hierarchy-of-the-source-code.html)). We found no picture of modules or types for Rust. "Class diagrams" has 2 votes.
- Above each item: number of uses, implementations, who wrote it. In the code: types, parameter names, and **a mark on hidden `&mut` borrows** ([help](https://www.jetbrains.com/help/rust/viewing-reference-information.html)).
- Copy the full path of an item, `a::b::c` ([2026.2](https://blog.jetbrains.com/rust/2026/07/22/whats-new-in-rustrover-2026-2/)).

### Macros
- See what a macro turns into, one step or all the way, from an icon next to the call (help page above).
- **A tester for your own `macro_rules!`**: you type input, and see the output and which part came from where ([2026.2](https://blog.jetbrains.com/rust/2026/07/22/whats-new-in-rustrover-2026-2/)).

### `Cargo.toml`
- Completes crate names and versions, shows the newest version next to yours, finds unused crates and missing features, switches features on and off ([help](https://www.jetbrains.com/help/rust/toml-files.html)). It misses crates used only inside macros, says the same page.
- Code switched off by `cfg` turns gray ([help](https://www.jetbrains.com/help/rust/rust-cfg-support.html)). Code for `cfg(test)` and for several projects at once is a known weak spot, being rebuilt ([RUST-15247](https://youtrack.jetbrains.com/issue/RUST-15247)).

### Running
- Run and test from an icon next to the function, `cargo test` or nextest, doc examples too. Tests can rerun by themselves after a change ([help](https://www.jetbrains.com/help/rust/performing-tests.html)).
- Debugger with LLDB or GDB: attach, remote and chips, memory, assembly, all threads drawn as one tree ([2025.2](https://www.jetbrains.com/rust/whatsnew/2025-2/), [parallel stacks](https://www.jetbrains.com/help/rust/parallel-stacks-view.html)).
- Coverage: which lines ran ([help](https://www.jetbrains.com/help/rust/code-coverage.html)).
- Profiler with perf on Linux and DTrace on macOS, with a jump to the function ([2026.3](https://blog.jetbrains.com/rust/2026/11/05/new-in-rustrover-2026-3/)).
- Valgrind: the old plugin had it only inside CLion ([README](https://github.com/intellij-rust/intellij-rust#compatible-ides)). For RustRover we found nothing.

### Git and history
- Local History, changelists, shelves, a three-way merge window, commit from the editor. More in section 6.

---

## 4. The borrow checker

| Piece | What it does |
|---|---|
| Own check | "Reports basic borrow checker errors" ([list](https://www.jetbrains.com/help/inspectopedia/Rust.html)). The real errors come from the compiler |
| **Lifetime line** (2024.3) | Put the caret on a borrow error: a blue line on the left shows how far the variable lives, with a short comment at each end ([help](https://www.jetbrains.com/help/rust/variable-lifetime-visualization.html)). Works only when `cargo check` runs in the background |
| Marks on hidden `&mut` borrows (2025.2) | small words in the code where Rust borrows without you writing it ([2025.2](https://www.jetbrains.com/rust/whatsnew/2025-2/)) |

What's missing, in their own tracker:

- It only appears **after an error**. "Always show it" is open ([RUST-16931](https://youtrack.jetbrains.com/issue/RUST-16931)).
- It's bad with loops, where the borrow comes back around ([RUST-16436](https://youtrack.jetbrains.com/issue/RUST-16436)). A straight line from top to bottom can't show a circle.
- "Can be difficult to interpret without guidance", especially for beginners ([RUST-17982](https://youtrack.jetbrains.com/issue/RUST-17982)).
- A real "borrow visualizer" has been asked for since **January 2017** ([RUST-968](https://youtrack.jetbrains.com/issue/RUST-968), 7 votes). The answer then: their own type engine can't do it, because it doesn't know lifetimes.

That last point is a warning for us. rust-analyzer alone isn't enough either; the truth about borrows sits in the compiler. (Other files in this folder look at that.)

---

## 5. Its own engine: better or worse than rust-analyzer?

RustRover doesn't use rust-analyzer. It reads a project once into an index on disk, with only the declarations, and skips function bodies at first. rust-analyzer computes only what is asked and remembers it ([JetBrains post with people from both, May 2026](https://blog.jetbrains.com/rust/2026/05/29/how-rust-ides-understand-code/)). Both had to rebuild "basically the whole compiler frontend". Both run procedural macros in a separate program, because those can crash.

A RustRover developer, asked what it can do that rust-analyzer can't, named the things around it (debugger, `Cargo.toml` and so on) and said about reading code: "neither approach is perfect" ([HN, December 2025](https://news.ycombinator.com/item?id=46363752)). The same answer says the two share some components.

**Better:** moving code, change signature, the debugger, everything in one place, answers right after opening because the index is on disk **[claim]**.

**Worse:**

- **Errors that aren't errors.** We counted titles with "false positive" on 26 December 2026: 724 ever (the old plugin's years included), 103 open. In 2026: 82 new ones (counting "FP" too). They fix them, but it never ends, because they must copy "literally thousands of arbitrary rules" (same post). A fresh one: after an update, "hundreds of false positive E0616 errors" ([plugin reviews](https://plugins.jetbrains.com/plugin/22407-rust/reviews), December 2026). This comes from having their own type checker. **Taking errors from `cargo check` avoids it.**
- Macros: attribute macros can hide every use of a field ([RUST-12539](https://youtrack.jetbrains.com/issue/RUST-12539)); macro-heavy projects slow it down ([RUST-16441](https://youtrack.jetbrains.com/issue/RUST-16441), fixed).

We found no fair measurement of the two next to each other. JetBrains has a comparison page with VS Code (1 October 2026), but our reader couldn't open it, and it's marketing. A "benchmark" on dev.to has version numbers that don't fit together; we ignored it.

---

## 6. JetBrains ideas that fit a map

**Local History.** Every change is kept, with or without git, also changes made by other programs. Moments get names by themselves: "tests ran", "commit". You can put your own label before something risky, look at the past of one folder or of a selected piece of code, and take back one piece ([help](https://www.jetbrains.com/help/rust/local-history.html)). Limits: 5 working days by default, and **it's wiped when you install a new version**. This is very close to the owner's "a step is both a move on the map and a deleted line".

**Preview of a refactoring.** The list of places that will change, each one can be taken out. On a map it can be better than a list: the boxes that will change light up, and the numbers say how many places in each.

**Conflicts before writing.** Section 1.3.

**Suggested refactoring.** You don't start a rename. You type, and it asks if the rest should follow. The least hassle of all.

**Search Everywhere.** One box for all of it. Strata has search already; commands belong in it too.

**Last place edited, recent places.** Cheap, and on a map easy to get lost without.

**Tests that rerun by themselves**, and a green or red mark on the box.

**Changelists.** Groups of unfinished changes. Handy, but it's git work in a second system next to git. Few would miss it.

---

## 7. Price, licence, privacy

- **Free for non-commercial use** since May 2024: learning, hobby, open source without pay, content creation. Needs an account.
- **Paid: $69 a year** for one person ([buy page](https://www.jetbrains.com/rust/buy/), through a search result). **$229 a year** per person for companies ([September 2024 post](https://blog.jetbrains.com/rust/2024/09/05/pricing-and-licensing-changes-in-rustrover-and-the-rust-plugin/), through a search result). Prices are reported to rise about 8 to 11 % on 1 February 2027 ([The New Stack](https://thenewstack.io/jetbrains-ide-subscription-price-hikes/), through a search result). We couldn't open the price pages ourselves.
- Closed source. Its open ancestor stopped in 2023, and people are still angry. The plugin's reviews are full of it ([reviews](https://plugins.jetbrains.com/plugin/22407-rust/reviews)).
- **With the free licence you can't switch off usage data**: "data-sharing consent is mandatory and cannot be disabled" ([help, 2026.3](https://www.jetbrains.com/help/rust/settings-usage-statistics.html)). It says no code is collected. Crash and freeze reports also go out by themselves since 2026.3; that one you can turn off ([post](https://blog.jetbrains.com/rust/2026/11/05/new-in-rustrover-2026-3/)).

---

## 8. What users say

Single voices, not a survey.

**Love**
- "the best AST suggestions and refactoring support out there. It works in gigantic workspaces" ([HN, June 2025](https://news.ycombinator.com/item?id=44317177)).
- "far ahead of anything else in terms of introspection, refactoring, and working on multi-file projects", from someone who also hates "how they are greedy on CPU and RAM" ([HN, December 2026](https://news.ycombinator.com/item?id=50911558)).
- Someone who went back to VS Code "kept rust rover installed for when I do need those refactors" ([Rust forum, October 2024](https://users.rust-lang.org/t/rust-rover-users-how-do-you-rate-it/119074)). **So moving code alone is enough reason to keep a whole second editor.**

**Hate**
- Weight. 4.5 GB in one report ([HN, January 2026](https://news.ycombinator.com/item?id=46715576)); 12 GB with 500 crates ([RUST-19682](https://youtrack.jetbrains.com/issue/RUST-19682)); another never saw more than 2 to 3 GB ([HN](https://news.ycombinator.com/item?id=47500011)).
- Freezes. One bug in 2025.2 kept all cores at 90 to 95 % while typing. The cause was a delay setting that had become 0 ms instead of 300 ms ([Rust forum](https://users.rust-lang.org/t/little-fix-for-high-cpu-utilization-in-rustrover-since-2025-2/133823)). New freeze reports still came in December 2026 ([RUST-21879](https://youtrack.jetbrains.com/issue/RUST-21879)).
- The debugger: values that don't show, breakpoints that don't stop, worst on Windows (forum thread above, 2024).
- Fear of being forgotten for AI features: "they have been neglecting anything non-AI" ([HN, September 2026](https://news.ycombinator.com/item?id=49799930)). The 2026.3 post opens with AI too.

---

## 9. What Strata should take from this

"How hard" is a guess from reading, not a measurement.

### Must have

| # | What | Why | How hard |
|---|---|---|---|
| 1 | **Drag a box to move it**: a file, a folder, a function, a type with its `impl` blocks. `mod` lines, `use` paths, visibility and trait imports follow | rust-analyzer can't, its wish has 104 reactions, and dragging is what a map is made for. Best single reason to use Strata | **Hard.** Follow the nine steps of 1.1. rust-analyzer tells us who points where; we write the new paths ourselves. Start with files inside one crate, then items, then other crates |
| 2 | **Compute all, show, then write, then one undo** | makes 1 safe. Undo must take back files *and* text together | Medium. Build it first, everything else uses it |
| 3 | **Check that every name still points to the same thing**, before and after | catches what `cargo check` misses (RUST-21938, RUST-21937). RustRover doesn't do it | Medium. Ask rust-analyzer about the changed names again. It doesn't catch code that now runs in another order |
| 4 | **Rename**, by typing over the name | rust-analyzer does the work, and warns about local clashes | Easy to medium. Its warning must be shown, not swallowed |
| 5 | **Delete = safe delete.** Shows who still uses it, and removes the `mod` line and dead `use` lines | missing in RustRover for Rust | Medium. Strata already knows every use |
| 6 | **The module tree heals itself**: new file, pasted file, new folder, a move made by another program | RustRover's open list is full of these small daily things | Medium |
| 7 | **Type and borrow errors only from the compiler** (`cargo check`). From rust-analyzer only the quick ones, like a typo or a file with no `mod` line | an error that isn't one costs trust. JetBrains has had 724 reports | Easy |

### Great

| # | What | Why | How hard |
|---|---|---|---|
| 8 | **Local History that never gets lost**: text and map in one line of time, with names for moments | exactly the owner's idea of a "step", and better than JetBrains' five days | Medium |
| 9 | Preview **on the map**: boxes that will change light up, with counts, and any can be left out | we saw it nowhere; a list hides how far a change reaches | Medium, once 2 exists |
| 10 | `foo.rs` and `foo/` as **one box**, and a switch between the two styles that respects the project's habit | 12 votes at JetBrains, free for us | Easy |
| 11 | Make things `pub(crate)`, not `pub`, when a move needs it | smaller change than what the open plugin does | Easy |
| 12 | Marks on hidden `&mut` borrows, as part of the borrow helper | helps before the error comes | Medium. rust-analyzer has hints for this too; to be checked |
| 13 | Uses grouped in plain words (called, created, read, changed, in tests), and **tests can be hidden** | 31 votes | Easy, mostly there |
| 14 | Postfix (`x.if`, `x.match`) and Alt+Enter fixes | makes writing quick | Easy, rust-analyzer brings its own set |
| 15 | Macro result right in the box, and later the macro tester | hard to read otherwise | First part easy, tester hard |
| 16 | `Cargo.toml` with newest versions and unused crates | useful in an "Overview" tab | Medium |
| 17 | Run a test from its box, with a mark for green or red | closes the loop: change, check, done | Easy to medium |

### Skip

| What | Why |
|---|---|
| An own type checker | JetBrains has fought false alarms for years, with a whole team |
| Extract variable and inline, written by us | subtle, see section 2. Take rust-analyzer's, and only if check 3 passes |
| A debugger of our own | huge work, and still their top complaint. Maybe connect to an existing one much later |
| Changelists and shelves | git does it; a second system confuses |
| Database, web, HTTP client, REPL, remote servers | nothing to do with understanding Rust |
| Diagrams of types as a separate view | 2 votes. The map *is* the picture |
| 180 switches for checks | Clippy has them already |

## 10. Traps

1. **"It compiles" isn't "it's right."** Two of the rename bugs compile and give another result.
2. **The fallback path.** "Refactor anyway" writes code that is known to be broken. If Strata offers it, the broken places must stay visible on the map until fixed.
3. **Dragging by accident.** On a map you also drag to look around, or to arrange boxes. Moving a box on the canvas and moving code to another module must be **clearly different actions**. Even in JetBrains' file tree, dragging one file used to open a move window for its parent folder ([2024.2](https://www.jetbrains.com/rust/whatsnew/2024-2/)).
4. **Special cases to say no to, politely**: `#[path]`, `include!`, one file used by two crates, macros in the same crate, code behind `cfg`. RustRover refuses the first and has open bugs in the others. A clear "I can't move this, because..." is better than a guess.
5. **Two crates in one package.** With `main.rs` and `lib.rs` side by side, `crate::x` and `my_crate::x` aren't the same. RustRover still gets this wrong ([RUST-17253](https://youtrack.jetbrains.com/issue/RUST-17253)).
6. **Code that's switched off.** A rename doesn't see code behind a feature that is off, or for another system. RustRover's help says disabled code is left out of refactorings ([help](https://www.jetbrains.com/help/rust/rust-cfg-support.html)). Strata should at least search the text and say "3 places in switched-off code were not changed".
7. **Private things aren't checked everywhere** (1.3). They skipped it for speed. Better to run `cargo check` after a move and show what broke.
8. **Weight.** People forgive RustRover a lot for its refactorings, but not memory and freezes. Strata's rust-analyzer alone already takes 2.8 GB ([measured before](../../research/00_overview_and_comparison.md)). Don't re-check on every key press; that one 0 ms setting froze whole computers.
9. **Too much.** 180 checks, dozens of windows, databases. That is what "bloat" looks like when every single part was a good idea.

## 11. What we couldn't find out

- Whether today's RustRover still follows the open code step by step. Only the class name in RUST-21188 and similar behaviour point to it.
- Whether undoing a move across many files is always one step. The help says only that undo covers refactorings.
- A fair speed or memory comparison with rust-analyzer.
- Whether usages in RustRover are split into read and changed for Rust. The open plugin has the rule (see [01](../../research/01_desktop_explorers.md)).
- Whether anyone at JetBrains is working on "Move visualization" ([RUST-18357](https://youtrack.jetbrains.com/issue/RUST-18357)), an open task with no text.
