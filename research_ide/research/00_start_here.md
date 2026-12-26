# The research, in one page

Collected on 26 December 2026: eight topics, each in a file of its own. Every file ends with what Strata should take from it, what to
skip, the traps, and what couldn't be confirmed. The plan that came out of it is in `../PROPOSAL.md`, part 2.

| File | What it's about | The one thing to remember |
|---|---|---|
| `01_rust_analyzer.md` | the engine under VS Code, Zed, Helix and Strata | It can do nearly everything Strata needs, but it can't move code to another folder, and it doesn't check borrowing anymore |
| `02_vscode_and_other_editors.md` | VS Code set up for Rust, Zed, Helix, Neovim and others | People leave an editor for boring reasons: search and replace, git, undo, reload |
| `03_rustrover.md` | RustRover by JetBrains | Moving code is what people keep it for, and it still has gaps |
| `04_seeing_the_borrow_checker.md` | every tool that draws borrowing, and a check of `borrow_check.rs` | A borrow ends at its last use, not at a `}`. The compiler can tell exactly where |
| `05_spatial_editors.md` | everyone who tried an editor without files and tabs | Users asked for the whole file back. Nobody has proven that a map beats tabs |
| `06_building_the_editor.md` | text, saving, undo, syncing, the `.strata` file | Typing is fast enough. Half-finished code is the problem |
| `07_refactoring.md` | rename and move, without breaking anything | "It compiles" is no proof. Comparing where every name leads is |
| `08_tools_and_pains.md` | cargo's tools, and what Rust people struggle with | Show every place of one error at once. That's what a map is good for |

## What we measured ourselves

With the rust-analyzer that Strata uses (0.3.3162), on a small shop project with traps in it. After each change it was built again.

| Change | What rust-analyzer did | Does it still compile? |
|---|---|---|
| Rename a file | changed all 6 places | yes |
| Rename a function | tests, `println!`, re-exports, and code that's switched off by a feature or for Windows | **no**: a `macro_rules!` body kept the old name. Links in comments did too |
| Rename a folder | the same | **no**, for the same reason |
| Move a file to another folder | **nothing** | **no** |
| `cart/mod.rs` to `cart.rs` | nothing, and nothing was needed | yes |

How fast it is while you type (one computer with 32 threads, other work was running, so only a rough guide):

| | ripgrep | tokio |
|---|---|---|
| Ready after opening | 5 s | 8 s |
| Its memory, right after that | 1.2 GB | 1.7 GB |
| Its own problems in a file, after a letter | 18 ms | 11 ms |
| Colors of a file | 27 ms | 22 ms |
| Who uses this function | 1 ms (1 place) | 250 ms (74 places) |

## Be careful with

- **How hard something is:** always a guess from reading. Nobody built any of it.
- **Votes and stars:** they say what people ask for, not what they need.
- **Most tools weren't run,** only read about. Each file says which ones were.
- The small tests in 01, 04, 06, 07 and 08 ran on one fast computer, mostly on Strata's own code.
