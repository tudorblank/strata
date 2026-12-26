# Refactoring that you can trust

Research for the "Strata as an IDE" idea. Date: 26 December 2026.

How to read it: **[ran]** = I checked it here, on tiny projects of my own, with rustc/cargo 1.100.1. **[source]** = I read it in the tool's own code. **[docs]** = the official documentation says so. **[claimed]** = somebody says so, and I didn't check.

## 1. The rules of Rust's modules

### Where a file must be

| rule | example | |
|---|---|---|
| `mod b;` in `a.rs` means `a/b.rs` or `a/b/mod.rs`, not `b.rs` next to it | `b.rs` next to it: error E0583 | [ran] [docs][mod] |
| `mod b;` in `a/mod.rs`, `main.rs` or `lib.rs` means `b.rs` next to it | same file text, other place | [docs][mod] |
| `a.rs` and `a/mod.rs` may not both exist | error E0761 | [ran] [docs][mod] |
| `#[path = "x.rs"] mod b;` counts from the folder the file is in, not from where children normally are | in `src/a.rs` it's `src/x.rs`, not `src/a/x.rs` | [ran] [docs][mod] |
| inside `mod i { }` the same line counts from where the children of `i` are: `a/i/x.rs`, for `a.rs` and for `a/mod.rs` | so turning `a/mod.rs` into `a.rs` breaks a plain `#[path]` and leaves this one alone | [ran] for `a.rs`, [docs][mod] for both |
| a file loaded with `#[path]` counts as a `mod.rs`: its children are next to it | `#[path="x/a.rs"] mod a;` + `mod b;` in it: `x/b.rs` | [ran] |
| `mod r#try;` means `try.rs` | | [ran] |
| `mod a;` in a function body isn't allowed without `#[path]` | | [ran] |
| `#[cfg(windows)] mod w;`: on Linux the file may be missing, and nobody complains | the compiler never looks at it | [ran] |

[mod]: https://doc.rust-lang.org/reference/items/modules.html

### Who may use it

- Private means: this module **and everything inside it**. So a function that reads a private field works in a child module and breaks in a sibling (E0616) [ran].
- `pub(super)` moves along with the item: after a move it means another module. `pub(in some::path)` may only name an ancestor (E0742) [ran], and since 2018 must start with `crate`, `self` or `super` ([reference](https://doc.rust-lang.org/reference/visibility-and-privacy.html)).
- `pub` isn't enough: every module above it must be reachable too, or there must be a `pub use` (same page).
- A `pub use` can't open something wider than the item itself: `pub use` of a `pub(crate)` function is E0364 [ran].
- A private method belongs to the module where its `impl` is written, not to the module of the type. Move only the `impl` and `S.hi()` becomes E0624 [ran]. The `impl` itself may be anywhere in the crate [ran].

### What a name means

- An item or a normal `use` quietly beats a glob (`use x::*`). Two globs with the same name are fine until somebody uses the name (E0659) [ran] ([reference](https://doc.rust-lang.org/reference/items/use-declarations.html)).
- A module named like a dependency or like `std` quietly takes over `use std::...` in the same module [ran, 2018, 2021 and 2024].
- `super::` is counted from where the code is. After a move it can find another item with the same name. **It compiles, and does something else** [ran].
- A method of a trait only works if the trait is in scope (E0599) [ran]. So moved code needs `use` lines for names that are nowhere in its text.
- A constant in a `match` that is no longer imported becomes a variable that matches everything. It compiles, with a warning [ran].
- `macro_rules!` without `#[macro_export]` or `pub(crate) use` works from top to bottom: `mod a;` must come after the macro. So sorting `mod` lines can break the build [ran].
- Names inside a `macro_rules!` body are looked up where the macro is **used** (except `$crate::...` and local variables) [ran]. Move the macro, and it's the callers that break.

### Editions

- 2015: `use a::f` starts at the crate root. Since 2018 it starts here, or at a dependency. The same text compiles in 2015 and is E0432 in 2018 [ran].
- `gen` is a normal name until 2021 and a keyword in 2024 [ran]. The same for `async`, `await`, `dyn`, `try` since 2018.
- Crates in one workspace can have different editions. So moving code to another crate can change what it means.

### Things that follow the place and that no name check sees

These compile and behave differently:

- `include_str!`, `include_bytes!` and `include!` count from the file they're in [ran].
- `module_path!()`, `file!()` and `type_name` contain the path [ran]. So do log filters such as `RUST_LOG=shop::cart=debug`, names of snapshot files, and `cargo test cart::` in a CI script.
- `env!("CARGO_PKG_NAME")` and `cfg!(feature = "...")` are about the crate the code is in. After moving code to a new crate, `cfg!(feature = "fast")` went from true to false. There's a warning, no error [ran].
- `#[derive(Debug)]` prints the name. `#[derive(Serialize)]` writes field and variant names to JSON. Renaming a field changes the file format, unless you add `#[serde(rename = "old")]` ([serde](https://serde.rs/field-attrs.html)).

### What can break, for each kind of change

**Rename a function, type, field...**
- [ ] every use, also in tests, examples, benches and other crates of the workspace
- [ ] `S { count }` shorthand, `use ... as`, `pub use`, names inside `println!("{count}")`
- [ ] bodies of `macro_rules!`; names that a macro glues together (`paste`)
- [ ] the new name already exists here, or hides a glob, or is hidden by a local name, or wins from a trait's method
- [ ] code that's switched off here
- [ ] doc links, doc examples, README
- [ ] names that become text: `Debug`, `Serialize`, command line options
- [ ] a public name of a library: other people's code

**Move a function or type to another file.** Everything above, plus:
- [ ] what it uses: `use` lines, with traits; private things it could reach before; `super::` and `self::`
- [ ] who uses it: `use` lines, full paths, and people who got it through a glob
- [ ] its own `pub(super)`, `pub(in ...)`, or nothing at all
- [ ] its `impl` blocks: private methods and fields are private to where they're written
- [ ] comments and attributes above it; `#[cfg(...)]` on the old `mod`, that also covered the item
- [ ] `include_str!`, `module_path!()`; macros that only exist further down

**Move or rename a file or folder.** The same for all that's in it, plus:
- [ ] take the `mod` line out of the old parent and put it in the new one, with its attributes, doc comments and `pub`
- [ ] a new parent that doesn't exist yet: a new `x.rs` or `x/mod.rs`, written the way the project does it
- [ ] the folder of its children goes along
- [ ] `a.rs` and `a/mod.rs` at once; `#[path]`; the same file loaded twice
- [ ] `src/bin/`, `examples/`, `tests/`, `benches/`: cargo makes a program or test of every file there. A module that lands in `src/bin/` is E0601, "no main" [ran]. A shared file in `tests/` becomes an empty test; `tests/common/mod.rs` doesn't [ran for the first half]
- [ ] paths in `Cargo.toml` (`[[bin]] path`, `build`, `include`), in build.rs, in CI

**Split a file, merge two files.** These are moves of several things at once. Merge also: two things with the same name, two `use` lines with the same name for something else, two `mod tests`.

**Turn a module into a crate.** The hardest, because a crate is a wall:
- [ ] `impl Type` must be in the type's own crate (E0116), `impl Trait for Type` in the crate of one of both (E0117) [ran]
- [ ] crates can't need each other in a circle [ran]. Modules can, and often do
- [ ] `pub(crate)` stops at the wall: what the rest uses must become `pub`, and be reachable
- [ ] `crate::` means something else on both sides; macros need `#[macro_export]` and `$crate`
- [ ] `#[cfg(test)]` helpers can't be seen from another crate's tests (E0425) [ran]
- [ ] `#[non_exhaustive]` starts to count: a `match` needs `_` (E0004) [ran]
- [ ] features must be passed on, or `cfg!(feature)` is quietly false [ran]
- [ ] `Cargo.toml`: dependencies the code uses, same versions and features (or `workspace = true`), edition, lints. `[profile]` and `[patch]` only count in the root ([docs](https://doc.rust-lang.org/cargo/reference/workspaces.html))
- [ ] a path dependency inside the workspace folder becomes a member by itself [ran]. A new crate that nobody depends on yet and isn't in `members` is an error [ran]

## 2. What rust-analyzer does today

Tested with the rust-analyzer that Strata already uses (0.3.3162), on tiny projects, over LSP. Code read at commit `7a25ec2` (25 December 2026).

### Rename

| what I renamed | result |
|---|---|
| a function used in `src/`, `tests/`, `examples/` and test modules | right [ran] |
| a use inside `println!("{}", old())` and inside a macro's arguments | right [ran] |
| a function whose name is an argument of a macro (`make!(made)`) | right, in the macro call too [ran] |
| a method of a trait, started from one `impl` | the trait, every `impl` and every call [ran] |
| `use a::f as g`, `pub use a::f` | right [ran] |
| a field with `S { count }` shorthand | right: `S { total: count }`, also in patterns [ran] |
| **the name in the body of a `macro_rules!`** (`old()`, `$crate::old()`) | **not changed. The build breaks** (E0425) [ran] |
| **`` [`old`] `` and `old()` examples in doc comments** | **not changed**. `cargo check` doesn't notice either. Open for years: [#18703](https://github.com/rust-lang/rust-analyzer/issues/18703), [#9573](https://github.com/rust-lang/rust-analyzer/issues/9573), [#8242](https://github.com/rust-lang/rust-analyzer/issues/8242) |
| **a file behind `#[cfg(windows)] mod w;`** | **not changed, and nobody says so** [ran] |
| a whole `#[cfg(windows)] fn` in a file that is on | changed, for plain paths [ran] |
| `#[cfg(windows)] { s.go(); }` in a body | **not changed** [ran]. "This is expected" ([#19999](https://github.com/rust-lang/rust-analyzer/issues/19999), closed 14 June 2025) |
| **a function to a name that already exists** | **does it, without a word**: two `fn b()` [ran] |
| **a function, so that it hides one from `use a::*`** | **does it, compiles, does something else** [ran]: it printed `a::go mine`, then `mine mine` |
| **a trait method to the name of the type's own method** | the same: compiles, quietly calls the other one [ran] |
| a local variable that hides another one | does it, and marks the edit with "This rename will change the program's meaning" [ran]. The only check there is, and only for local variables [source: `ide-db/src/rename.rs`, `source_edit_from_def`] |
| a name in a `use` that is two things at once (a module and a const) | breaks the other one: [#8140](https://github.com/rust-lang/rust-analyzer/issues/8140), open |

The source says it itself, about names in macros: "The correct behavior in such cases is probably to show a dialog to the user. Our current behavior is ¯\\\_(ツ)\_/¯." [source: `ide-db/src/rename.rs`, first lines]

### Modules, files and folders

| what | result |
|---|---|
| rename a module by its name (`mod shop;`) | right for `shop/mod.rs`, and for `shop.rs` + `shop/`: files, folder, paths, `pub(in crate::shop)` [ran] |
| the same with `#[path = "odd/file.rs"] mod a;` | **moves the file, leaves the `#[path]`: broken** [ran] |
| `include_str!("shop/t.txt")` when the folder is renamed | **not changed: broken** [ran] |
| `workspace/willRenameFiles` for a folder with `mod.rs` | right [ran] |
| the same for a folder with `shop.rs` next to it | **no answer**: it only looks for `shop/mod.rs` [ran, source] |
| the same for `shop.rs` that has a folder | changes the names, but says nothing of the folder: broken unless you move it too [ran] |
| **a file to another folder** | **no answer.** "Limit to single-level moves for now", in `handle_will_rename_files` [ran, source]. Asked for in 2021, still open: [#8872](https://github.com/rust-lang/rust-analyzer/issues/8872) |
| `mod a { ... }` to its own file | right, also with text over several lines, it kept my string's spaces [ran] |
| `a/mod.rs` to `a.rs` | only moves the file. **`#[path]` in it breaks** [ran], and `include_str!` must too, by the rule in part 1 |
| selected items to a new `mod modname { }` in the same file | right in my test: `use`, `pub(crate)`, callers [ran]. It has many open and closed bugs, for example a crash reported in December 2026 ([#23842](https://github.com/rust-lang/rust-analyzer/issues/23842)). It writes `pub(crate)` on everything, needed or not |
| **a function or type to another file that exists** | **there's nothing for it.** I looked through the list of all assists |
| change the parameters of a function everywhere | no: [#6499](https://github.com/rust-lang/rust-analyzer/issues/6499), open since 2020 |

So "rename once, never think about it again" is mostly there, with quiet holes. "Drag a file to another folder" isn't there at all.

## 3. What others do

**RustRover** has "Move" (F6) for items and for files. I couldn't run it, and I found no page that says exactly what it handles for Rust. But its Rust support comes from an open plugin (MIT, last commit 12 January 2024), and that code can be read: [intellij-rust, `refactoring/move`](https://github.com/intellij-rust/intellij-rust/tree/master/src/main/kotlin/org/rust/ide/refactoring/move) [source]. RustRover may do more by now.

- About 2,700 lines for the move itself, and 155 tests for moving one file and moving items. That's the honest size of this feature.
- Its order of work: look for a name that already exists there; check that everything can still be reached, both ways; fix `pub(in ...)`; move; make things more public where needed; fix paths and `use` in the moved code, trait imports too; fix paths and `use` everywhere else. `mod` lines and re-exports are handled.
- It refuses or skips: edition 2015, `mod` with `#[path]`, a file that is in no module tree, a file that two modules load, a module that already exists there. "Support references to macros in same crate" is a TODO.
- It shows conflicts before it does anything, with "Refactor Anyway" ([docs](https://www.jetbrains.com/help/rust/refactoring-source-code.html)).
- Its tests are a ready list of cases to copy as ideas: `test add 'self' prefix for paths if exists crate with same name`, `test move file when it is outside owning directory`, `test usages in other crates`.

**`cargo fix`** applies the compiler's own suggestions. It only sees code that is compiled: features and other systems need `--features` and `--target`, one run each ([docs](https://doc.rust-lang.org/cargo/commands/cargo-fix.html)). Good for cleaning up after a move (unused imports), not for the move.

**ast-grep** knows the shape of code, not what names mean. "ast-grep at the moment does not support": scope analysis, type information, data flow analysis ([FAQ](https://ast-grep.github.io/advanced/faq.html)). So it can't tell your `new` from another `new`. Right for "change this pattern everywhere", wrong for rename and move.

**comby** works on text with matching brackets, without a syntax tree ([FAQ](https://comby.dev/docs/faq)). The same verdict as ast-grep.

**cargo-modules** shows the module tree and finds files that no `mod` line mentions (`orphans`). As far as its page says, it changes nothing ([repo](https://github.com/regexident/cargo-modules)). Strata can see orphans itself.

**gopls (Go)** is the best example of the right manners: a rename that would hide something, or break an interface, **stops with an error that names both symbols**. It never does half of it ([docs](https://go.dev/gopls/features/transformation)). It still warns that behaviour can change through type assertions or reflection.

**REM** (research, 2023) and **REM2.0** (January 2026) do one thing: cut a piece of code out into a new function, and repair ownership and lifetimes.
- In 2023, on 40 cases from five popular projects: the IntelliJ Rust plugin made code that doesn't compile in 19, rust-analyzer in 16 ([paper](https://ilyasergey.net/assets/pdf/papers/rem-oopsla23.pdf)).
- REM2.0 uses rust-analyzer inside. On 40 new cases 33 compile (83%). It answers in milliseconds, and can sometimes prove that both versions do the same ([paper](https://arxiv.org/html/2601.19207v1)).
- I found no study about moving items, files or modules in Rust, and none about turning a module into a crate.

## 4. Can you trust automatic refactoring?

**The tools have bugs, and mostly the simple kind.** 518 bugs of Eclipse, IntelliJ and NetBeans, for Java ([2024](https://arxiv.org/html/2409.14610v1)):
- the result doesn't compile: 46.7%. A crash: 20.5%. **It compiles and does something else: 12.7%**;
- by kind: extract 28.8%, inline 17%, **move 15.4%**, rename 9.5%;
- 97.1% happen with the default options.

**People know the tools and don't use them for moving.** 1,183 people were asked, all users of JetBrains tools ([2021](https://ar5iv.labs.arxiv.org/html/2107.07357)):
- rename with the tool: 85.8%. **Move with the tool: 38.6%; with copy and paste: 57.5%**;
- why not: 48.4% weren't sure it would do what they wanted, 45.6% found it easier by hand, 15.9% had bad experiences;
- 82.2% find a preview useful, at least for some changes. The main reason: to see that everything is as intended;
- when they undo, for 71.2% it's because the result wasn't what they expected.

Older numbers agree: 86% of refactorings by hand, at Microsoft, 328 people ([2012, slides](https://web.cs.ucla.edu/~miryung/Publications/fse2012-refactoringstudy-slides.pdf)); tools used for 11% and 9% of refactorings by Eclipse and Mylyn developers ([2012](https://works.bepress.com/andrew_black/41), numbers from the abstract, seen in a search result).

**Preview or not?** Two studies seem to disagree. When asked, people want previews. When watched, they "rarely preview", and go on even when warned ([Vakilian and others, 2012](https://ieeexplore.ieee.org/document/6227190), from the abstract). They pick tools they can predict. So: a dialog that always comes gets clicked away. Do the simple thing at once, show where it changed, and stop only when there is a real question.

## 5. A safe recipe

The idea isn't new. Schäfer and de Moor rebuilt Eclipse's refactorings in 2010 in a much shorter and more correct way with one rule: remember what every name leads to, make the change, then check that "the name still binds to the intended declaration". If not: write the name out in full, or stop ([paper](https://static.aminer.org/pdf/20170130/pdfs/oopsla/m0r9fa2ihvvwgtkxw6sdpyiuobseb3qz.pdf)).

### The steps

1. **Before.** Ask where every name leads. Strata already does this for its lines (`links.rs`).
2. **Change, in memory only.** Give the new text to rust-analyzer with `didOpen` / `didChange`. Nothing is written. A file that exists only in memory works too: `mod b;` was found, `b::f` led to it, and its mistakes were reported [ran].
3. **After.** Ask again where every name leads, and compare. The item moved, so compare "the third name in this function", not line numbers.
   - the same item: good
   - **another item: stop.** Say it: "`go()` in main.rs:4 would now call your `go`, not `a::go`". Offer to write the full path, or another name
   - nothing: stop, or add the `use`
4. **`cargo check --all-targets` in a copy**, with its own build folder. rust-analyzer isn't enough (see below).
5. **Look again if files changed on disk** in the meantime. Then write everything, or nothing: write new files next to the old ones, then swap; keep the old texts until all is done.
6. **One undo** that puts back text, files, folders and `Cargo.toml` together. If a file was changed after that, say so and don't overwrite it.

### Does step 3 really work? I tried it

A small script of about 60 lines, with the rust-analyzer that Strata has:

| rename | what rust-analyzer said | what the comparison said |
|---|---|---|
| `mine` to `go`, while `use a::*` also brings a `go` | nothing | "line 4: `go` led to line 1, now to line 3" |
| trait method `go` to `run`, the type has its own `run` | nothing | "line 5: `go` led to line 1, now to line 4" |
| `release` to `drop` | nothing | "line 4: `drop` led to the library, now to line 3" |
| a harmless name | nothing | nothing |

All three compile and quietly do something else. The compiler has nothing to say about it. The comparison did.

**It's fast.** In a copy of Strata's own code (14,000 lines, 113,335 words) asking for every word took 3.6 s the first time, 1.7 s the second time, 2.9 s after a small change in memory [ran, one computer, macros and build scripts off]. It can be less: only files that mention the old name, the new name, or something that moved.

**What it can't see:** names that led nowhere before either (`macro_rules!` bodies, switched-off code), and everything that isn't a name (`Debug` output, `include_str!`, features).

### What rust-analyzer misses, so cargo is needed [ran, its experimental checks on]

| mistake | rust-analyzer |
|---|---|
| wrong `use`, unknown single name, missing file for `mod`, private field, private method, trait not in scope, wrong type | finds it |
| **`a::f()` that doesn't exist** | says nothing |
| **a private function called from outside** | says nothing |
| **two items with the same name** | says nothing |
| **used after it was moved, borrowed twice** | says nothing |

The first three are exactly what a rename or a move breaks.

### `cargo check` in a copy

On a copy of Strata: 32 s the first time (all dependencies), then 0.6 s after a change, or 3.1 s with tests [ran]. A big project with slow build scripts will take far longer. So do steps 2 and 3 while the person looks at the preview, and let cargo finish behind it.

**A trap that I fell into:** the project and its copy may not share one build folder. Cargo gave the copy, which had a type error in it, a green "Finished", because it had just checked the original and the copy's files were older [ran]. Give the copy its own folder, keep it between uses, and give changed files a new date.

### Code that's switched off, and macros: be honest

- rust-analyzer can read the project **as if it were Windows**. With `cargo.target = x86_64-pc-windows-gnu` it found and renamed the use in the Windows file, on Linux, **without that target being installed** [ran]. With `cargo.features = "all"` also the one behind a feature. `cargo check --target` for the same thing fails with E0463, because it needs the target's std [ran].
- So: read which `cfg`s the project has (Strata's files already know them), ask once per system that matters, and put the changes together. Costs one more rust-analyzer each time: 1 to 3 GB by the note in Strata's own code, for a real project.
- `#[cfg(not(feature = "x"))]` needs a run without the feature. "All features" isn't "all code".
- For the rest: look for the **same word** in places where no tool knows what it means: `macro_rules!` bodies, switched-off code, comments, text in quotes, `Cargo.toml`, README. Show it as a short list, "3 places I'm not sure about", with a checkbox each. Off by default, except doc links, where the path can be looked up.
- Never say "all done" when that list isn't empty.

### When others use your library

- Renaming, moving or removing something public is a breaking change ([Cargo's rules](https://doc.rust-lang.org/cargo/reference/semver.html)). Strata can know what's reachable from outside. Only ask then: "keep the old name too?"
- Keeping it: `pub use net::connect as open;`. Those same rules say to put `#[deprecated]` on it. **I tried that: nobody gets a warning** (rustc 1.100.1) [ran]. For a function, a small old function that calls the new one does warn.
- [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) (0.52.0, 2 December 2026) compares with the last release. It aims for no false alarms, but doesn't see changed types of fields and parameters, or generics. Useful before a release, not at every rename.
- It happens a lot: in 14,389 releases of the 1,000 most used crates, 3.2% broke their promise, and 17.2% of the crates did so at least once ([2023](https://predr.ag/blog/semver-violations-are-common-better-tooling-is-the-answer/)).

## 6. What Strata can do itself, and what needs rust-analyzer

| job | who | why |
|---|---|---|
| find all files, `mod` lines, `#[path]`, `cfg` on modules, orphans | Strata | `files.rs` already follows `mod` like the compiler does |
| where a file must go, `mod.rs` or `name.rs`, which folder goes along | Strata | clear rules, part 1. Follow what the project already does |
| move `mod` lines with their attributes and comments | Strata | cut and paste of text that `syn` found |
| fix `#[path]` and `include_str!` with a plain text path | Strata | relative paths. `concat!`/`env!` inside: warn |
| edit `Cargo.toml` and keep its comments | Strata, with `toml_edit` | I didn't test it |
| find all uses of a name | rust-analyzer | needs types: which `x.go()` is it? |
| rename | rust-analyzer, then Strata's checks | part 2 |
| a new path for a name after a move | both | the target is known from step 1. Try `crate::...`, or the way through `pub use`. rust-analyzer offers this too: for moved code in memory it said "Import `std::collections::HashMap`" and found `crate::Tool` through a `pub use` [ran]. It offered **nothing** for a private function |
| who may see it | Strata | the smallest that works: nothing, `pub(super)`, `pub(in ...)`, `pub(crate)`. Known from who uses it |
| moved code that needs a trait | rust-analyzer | the method call leads to the trait: add `use` |
| does it still compile | cargo | part 5 |
| extract a function | rust-analyzer | ownership and lifetimes. Then cargo, always |

**One thing to fix in Strata's own reader first:** `follow` in `files.rs` looks for the children of a file loaded with `#[path = "x/a.rs"]` in `x/a/`. The compiler looks in `x/` [ran]. Moving such files with today's rule would put them in the wrong place.

## What Strata should take from this

**Must have**

1. **Compare where every name leads, before and after.** No Rust tool that I read or tried does this. It's what makes "never think about it again" true, and it works for every change: rename, move, split, even code you typed yourself. *Medium: the questions are already in `links.rs`; matching the names after a move is the work.*
2. **Rename through rust-analyzer, plus what it forgets:** a name that already exists, doc links, `macro_rules!` bodies, switched-off code, `#[path]` and `include_str!`. *Easy to medium. Best value for the least work.*
3. **All or nothing, and one undo** for text, files and folders together. Nothing else is safe without it. *Medium. Build it first: every other point needs it.*
4. **Drag a file to another folder.** Asked for since 2021 and not in rust-analyzer. In Strata it's a drag of a box you already see. *Medium to hard: `mod` lines and folders are easy, paths and visibility are the work.*
5. **Say what you're not sure about.** A short list of places, not a general warning. *Easy.*

**Great**

6. **Drag a function or type to another file**, with its `impl` blocks. The same machine as 4. It's the refactoring people do by copy and paste most. *Hard. The IntelliJ plugin needed about 2,700 lines on top of a full IDE.*
7. **Show the change on the map**, not in a dialog: the box in its new place, the lines that change light up, a count ("12 places in 5 files"). Do it at once when all checks are green. Ask only when there's a question. *Medium.*
8. **Split and merge files**, `mod.rs` to `name.rs` and back. *Easy once 4 and 6 work.*
9. **Read it as another system** for projects with `cfg`. Only when they have it. *Easy to switch on, costs memory and time.*
10. **"This module could be a crate":** first only tell what's in the way: circles, `impl`s on the wrong side, `pub(crate)` things. That's useful by itself, and all from links Strata has. *Medium. Doing it for you: hard, later.*

**Skip**

- **Your own rename engine.** Types and macros are years of work. rust-analyzer has them.
- **ast-grep or comby inside**, for this. They don't know what a name means.
- **Your own "extract function".** The best research tool gets 33 of 40. Use rust-analyzer's, check with cargo, and take it back if it fails.
- **A preview dialog every time.** People click it away.
- **Checking semver at every change.** Before a release is enough.

**In what order:** 3, 2, 1, 5, then 4, then 6.

## Traps

- Compiling isn't proof. A rename and a `super::` that moved both compiled here and did something else.
- `willRenameFiles` gives no answer for a move to another folder, and no answer for `shop/` next to `shop.rs`. No answer isn't "nothing to change".
- rust-analyzer's module rename leaves `#[path]` and `include_str!` broken.
- If you tell rust-analyzer that you support `willRename`, its rename of a module gives only the file moves, without the text changes. You must then ask `willRenameFiles` for those [source: `handle_rename`]. Don't promise it, and you get everything at once, as in my tests.
- Every answer with edits has a note "Edit outside of the workspace" in its list of notes, also when there are none. Look at the edits, not at the list [ran, source].
- Never apply edits to a file that changed since you asked. Send versions, compare the text.
- Don't sort `mod` lines: `macro_rules!` depends on their order.
- Don't make everything `pub(crate)` to be safe. It's the easy way out, and it ruins what Strata shows about who may use what.
- One build folder for the project and its copy gives false green.
- Don't run `cargo fix` or a formatter over the whole project after a move. It changes lines nobody asked about.
- `Foo.rs` to `foo.rs` is the same file on most Windows and Mac disks: go through a third name. (Known from general experience, not tested.)
- Edition 2015, and one file loaded by two `mod` lines: say "I can't move this" and stop. RustRover's ancestor did the same.
- A derive that writes names (`Serialize`): a renamed field compiles, and yesterday's saved files don't open anymore. Offer `#[serde(rename = "old")]`.

## What I couldn't check

- RustRover itself: not installed, and I found no list of what its Move for Rust handles or where it fails. Part 3 is from its open ancestor of January 2024.
- Big projects: all timings are from Strata's own code. Nothing here says how it goes with 500,000 lines.
- `toml_edit`, and doing "module to crate" from start to end.
- The Eclipse/Mylyn and "rarely preview" numbers come from abstracts, not from the full papers.
