# Features

Everything we want, and in which step of `ROADMAP.md` it comes. An idea that isn't in here doesn't get built before it is.

**The test for each one:** does it help somebody write or understand Rust? If the answer needs a long story, it's bloat.

## The map (there already, and it stays)

Zooming from the whole project to the code · who uses what · what leads here, what it sets off · what changed · reading a change in order · notes · moving boxes · search · tabs with projects.

## New

| Feature | What it does for you | Step | Seen at |
|---|---|---|---|
| **Keeps up by itself** | the map is never old | 1 | every editor |
| **Boxes survive broken code** | the map stays calm while you type | 1 | nobody we found |
| **Errors on the map** | see where it hurts, from far away | 2 | new |
| **All places of one error at once** | "expected because of *this*", in another file, side by side | 2 | new |
| **Borrow errors as a drawing** | borrowed here, trouble here, still needed here | 2 | RustRover draws a small line |
| **The long explanation next to it** | what the compiler means, in full | 2 | `rustc --explain` |
| **Clippy, quietly** | better habits, only when there are no errors | 2 | clippy |
| **`.strata` in the project** | notes travel with the code | 3 | new |
| **Folders tab** | the structure as you know it, and it does the same as the map | 3, moving in 7 | every editor |
| **Plain text, one click away** | the whole file, always | 4 | what users of other spatial editors missed |
| **Animation between map and text** | you always know where you are | 4 | new |
| **One history, with messages** | Ctrl Z for everything, and you see what it was | 4 | new |
| **Your text survives** a crash, and a change on disk | trust | 4 | Zed, Helix |
| **Completion** with `use` lines, and `x.if`, `x.match` | less typing | 4 | rust-analyzer, RustRover |
| **Quick fixes** the compiler is sure about | one click | 4 | cargo, RustRover |
| **`use` lines sorted and cleaned** | the most wanted thing in rust-analyzer | 4 | RustRover |
| **What's hidden, on request** | left-out lifetimes, hidden `&mut`, what a closure takes along | 4 | rust-analyzer |
| **What a macro really writes** | right in the box | 4 | cargo-expand, rust-analyzer |
| **History of each file** | back to an hour ago, without git | 4 | RustRover |
| **Rename with proof** | never think about it again | 5 | the proof is new |
| **Delete with a look first** | who still uses it, and its `mod` line goes too | 5 | missing in RustRover |
| **Typing in a function's box** | edit from any view | 6 | new for a whole project |
| **A list you can type in** | all uses on one page | 6 | Zed |
| **New file, and its `mod` line** | a file becomes a box at once | 6 | RustRover, in part |
| **Moving files and folders** | `mod`, `use`, `super::` follow | 7 | RustRover only |
| **Moving functions and types** | the same, with their `impl` blocks | 7 | RustRover only |
| **The move shown on the map first** | "12 places in 5 files", lit up | 7 | new |
| **`mod.rs` or `cart.rs`** | switch between the two styles | 7 | RustRover |
| **Borrow bars** | who sleeps, who's awake, and until which line | 8 | RustOwl is close |
| **Tests on their box** | green or red, and which tests come through here | 8 | RustRover, in part |
| **"Why is this built again?"** | the biggest pain that nobody shows | 8 | new |
| **`Cargo.toml` as a real place** | newest versions, unused crates, features | 8 | RustRover, VS Code |
| **What I use from a crate** | a library as one box, with only your calls | 8 | new |

## Where the truth comes from

| Tool | What Strata takes from it | Now |
|---|---|---|
| cargo metadata | packages, programs, where the code starts | used |
| rust-analyzer | where every name leads, renaming, completion, hidden types | used, to read |
| syn | what a file is made of: the boxes | used |
| git | what changed, and who wrote it | used |
| cargo check (rustc) | errors, with all their places. The only one that knows borrowing | step 2 |
| clippy | advice | step 2 |
| rustfmt | layout, on save | step 4 |
| rustc's borrow facts | how long each borrow lives. Unofficial, so it can be missing | step 8 |
| cargo test | which tests there are, and if they pass | step 8 |
| rustdoc | **not needed for now:** its data for programs only exists in nightly Rust, and Strata sees what's public in the code itself | no |

They don't all know the same. rust-analyzer is quick but doesn't check borrowing. The compiler knows everything, but only about saved files. So each fact on the map
comes from the one that really knows it.

## Not in Strata

An AI, plugins, a minimap, icon themes, health scores, other languages, a database or web tools, every borrow in a file at once, animations that explain nothing.
