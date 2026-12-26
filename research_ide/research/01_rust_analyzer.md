# rust-analyzer as the engine of an IDE

Seen on 2026-12-26. Source code read at commit [`7a25ec2`](https://github.com/rust-lang/rust-analyzer/tree/7a25ec2e3a7927483fe7a61937c6dbc4c47ed87c) (2026-12-25). Trials were done with the version Strata already uses, 0.3.3162.

How to read this:

- **[tried]** = run here, on small test projects or on a copy of Strata's own code.
- **[source]** = read in rust-analyzer's code or docs, not run.
- **[claim]** = what somebody says in an issue or post. Not checked.
- **[inference]** = a conclusion drawn here.

What `research/03_rust_tools_and_data.md` already covers (SCIP, read/write, call hierarchy, how updates work, `ra_ap_*` cost) is not repeated.

## Short version

1. **Yes, it can be the engine.** On Strata's own code, a live rust-analyzer recolours a file 46 ms after an edit and offers completions in 30 ms. [tried]
2. **Rename is very good, not perfect.** It misses `macro_rules!` bodies, doc links, comments, and files switched off by `cfg`. So "rename and never think about it again" needs a check afterwards. [tried]
3. **Moving a file to another folder does nothing at all.** No `mod` line, no `use` path. Open request since 2021. Strata has to build this. [tried]
4. **It has no borrow checker any more.** The unfinished one was removed in August 2026. Borrow errors come only from `cargo check`. [source]
5. **`cargo check` reads the disk, not the editor.** Unsaved text gets no borrow errors. On Strata's code a check after a save took 0.7 s. [tried]
6. **It wants memory and a warm-up.** 2.4 GB and 3 to 13 s for Strata itself. There is no cache on disk. [tried]
7. **Talk to it over LSP.** Everything Strata needs is there. The library route breaks weekly.

## What it can do, by what you get

Full lists: [LSP extensions](https://github.com/rust-lang/rust-analyzer/blob/7a25ec2e3a7927483fe7a61937c6dbc4c47ed87c/docs/book/src/contributing/lsp-extensions.md), [settings](https://rust-analyzer.github.io/book/configuration.html), [assists](https://rust-analyzer.github.io/book/assists.html), [what the server announces](https://github.com/rust-lang/rust-analyzer/blob/7a25ec2e3a7927483fe7a61937c6dbc4c47ed87c/crates/rust-analyzer/src/lsp/capabilities.rs). All rows are [source] unless marked.

### Reading

| You get | Request | Note |
|---|---|---|
| Colours by meaning | `semanticTokens` full, changes only, or a range | `mutable`, `consuming` and `unsafe` marks included |
| Type, docs, size of a thing | `hover`, also for a selected expression | shows size, alignment, and whether dropping it does work |
| Go to definition, declaration, type, implementations | standard | |
| All uses; calls in and out | `references`, `callHierarchy` | |
| Highlight related | `documentHighlight` | on `?` or `return`: all exits of the function. On `\|`: what the closure captures. On `break`: its loop |
| Outline, folding, grow the selection | standard | |
| Module up and down | `experimental/parentModule`, `childModules` | |
| What a macro becomes | `rust-analyzer/expandMacro` | [tried] `sq!(3)` gives `3 * 3` |
| Memory layout | `rust-analyzer/viewRecursiveMemoryLayout` | [tried] every field with offset and size, nested |
| Why a trait does not fit | `rust-analyzer/getFailedObligations` | raw data, made for debugging |
| Docs page, `Cargo.toml` of this file, tests that touch this | `externalDocs`, `openCargoToml`, `relatedTests` | |
| Its own inner views | `viewHir`, `viewMir`, `viewSyntaxTree`, `viewItemTree` | for rust-analyzer's developers |

There is **no type hierarchy** and **no list of errors for the whole project** (`workspace_diagnostics: false`).

### Hints drawn into the code

On by default: types of variables, names of arguments, types along a method chain, a label after a long block's `}` (25 lines or more), implied `dyn`. Off by default, and interesting:

| Hint | What a trial showed [tried] |
|---|---|
| Closure captures | `\|\| {...}` got `(&mut acc, &name)`: which values it holds, and how. **Correct and clear**, except that the hint puts the word `move` in front although the closure was not a `move` one |
| Adjustments | `acc.add(1)` got `(&mut acc).add(1)`: the borrow the compiler adds. Correct, but noisy: `i < 5` became `&i < &5` |
| Left-out lifetimes | `fn first(a: &str) -> &str` got `<'0>(a: &'0 str) -> &'0 str`. Correct |
| Implicit drops | At the closing `}`: `drop(acc) drop(kept) drop(name)`. But `name` had been **moved** into `kept`. So this hint is **wrong for moved values**. The code has no check for moves ([source](https://github.com/rust-lang/rust-analyzer/blob/7a25ec2e3a7927483fe7a61937c6dbc4c47ed87c/crates/ide/src/inlay_hints/implicit_drop.rs)) |

### Writing

- **Completion** with automatic import, methods of a value, fields, macros, keywords, module files, words inside format strings and environment variables. Optional: "term search", which builds an expression of the needed type (off by default).
- **Postfix snippets**: write a value, then `.`: `if`, `ifl`, `match`, `while`, `for`, `let`, `letm`, `lete`, `not`, `ref`, `refm`, `deref`, `box`, `new`, `drop`, `return`, `break`, `const`, `unsafe`, `call`, `dbg`, `dbgr`; on strings `format`, `println`, `panic`, `logi` and so on. You can add your own (`.ok` to `Ok(...)`). [source](https://github.com/rust-lang/rust-analyzer/blob/7a25ec2e3a7927483fe7a61937c6dbc4c47ed87c/crates/ide-completion/src/completions/postfix.rs)
- **Signature help** while filling in arguments.
- **Typing help**: Enter continues a `///` comment, `=` adds the `;`, `{` adds its `}`. Join lines, matching brace, move an item up or down.
- **Formatting** through rustfmt. 13 ms for a small file [tried]. Range formatting needs nightly.
- **Search and replace by structure** (`experimental/ssr`): `$a.add($b) ==>> $a.plus($b)`. [tried] It found both calls in the test file. For paths it compares what a name means, not how it is written.

### Assists

169 are documented in the code. The ones that matter most, by need:

| Need | Assists |
|---|---|
| Fix a missing thing | `auto_import`, `add_missing_match_arms`, `add_impl_missing_members`, `generate_function` (from a call that does not exist yet), `generate_enum_variant`, `fix_visibility`, `add_turbo_fish` |
| Cut code into pieces | `extract_function`, `extract_variable`, `extract_constant`, `extract_module`, `extract_type_alias`, `extract_struct_from_enum_variant` |
| Put pieces back | `inline_call`, `inline_into_callers`, `inline_local_variable`, `inline_macro`, `inline_type_alias_uses` |
| Files and modules | `move_module_to_file`, `move_to_mod_rs`, `move_from_mod_rs` |
| Imports | `merge_imports`, `unmerge_imports`, `expand_glob_import`, `remove_unused_imports`, `replace_qualified_name_with_use` |
| Change a type and all its uses | `convert_bool_to_enum`, `convert_tuple_struct_to_named_struct` and back, `convert_tuple_return_type_to_struct`, `wrap_return_type_in_result` / `_option` and unwrap, `remove_unused_param` |
| Boilerplate | `generate_new`, `generate_getter`, `generate_setter`, `generate_impl`, `generate_trait_impl`, `generate_derive`, `generate_default_from_new`, `generate_delegate_methods`, `generate_from_impl_for_enum`, `generate_trait_from_impl`, `replace_derive_with_manual_impl` |
| Flatten logic | `convert_to_guarded_return`, `invert_if`, `replace_if_let_with_match` and back, `merge_match_arms`, `convert_match_to_let_else`, `unwrap_block` |
| Learn what sugar means | `desugar_try_expr_match`, `introduce_named_lifetime`, `add_explicit_type`, `add_explicit_method_call_deref`, `qualify_method_call` |

**Not there, and people ask:** move an item to another file ([2178](https://github.com/rust-lang/rust-analyzer/issues/2178)), tidy all imports ([5131](https://github.com/rust-lang/rust-analyzer/issues/5131), most wanted of all open issues, 271 votes), add all missing imports at once ([12761](https://github.com/rust-lang/rust-analyzer/issues/12761)), add an argument to a function and all its calls ([6499](https://github.com/rust-lang/rust-analyzer/issues/6499)), help inside `Cargo.toml` ([15741](https://github.com/rust-lang/rust-analyzer/issues/15741)).

### Running

- **Runnables**: a list of `cargo` commands for each `main`, test, doc test and benchmark, with its place in the file. [tried]
- **Test list** (`experimental/discoverTest`, `runTest`) for a test panel, with results as they come.
- **Interpret function**: runs a function without compiling. [tried] A small test passed in 0.06 ms. Running tests this way is off by default and marked experimental ([setting](https://rust-analyzer.github.io/book/configuration.html)).

## Errors: its own, and those from `cargo check`

One test file with 17 mistakes, unsaved. [tried] For `cargo check` the line with the syntax error was taken out first, because a syntax error stops it from finding anything else.

| Mistake | rust-analyzer | with `experimental` on | `cargo check` |
|---|---|---|---|
| Syntax error (not run with `cargo check`), wrong type, wrong number of arguments, missing match arm, missing trait function, missing `unsafe` | yes | yes | yes |
| Unknown name, unknown field, unknown method, trait does not fit | no | yes | yes |
| Used after move, two `&mut`, missing `mut`, reference to a dead value | **no** | **no** | yes |
| Unused variable, `mut` not needed | **no** | **no** | yes |

- **Why no borrow errors:** the borrow checker was removed on 2026-08-05. The reason given: "Our borrowck is both hopeless and not important". [23043](https://github.com/rust-lang/rust-analyzer/pull/23043). Older posts that promise it are out of date.
- **False alarms** are why some errors are "experimental". Searching the issues of 2026 for "false positive" finds more than 20, many about macros and types. Example: [22877](https://github.com/rust-lang/rust-analyzer/issues/22877).
- **`cargo check` runs on save and reads the disk.** [tried] A borrow error was typed, `didSave` was sent, but the file was not written: the check ran and found nothing. After writing it: error found, 0.66 s.
- **Time of a check after a save** on the Strata copy: 0.7 s. The very first: 23 s. [tried]
- **Live errors without saving** are an open wish since 2020: [3107](https://github.com/rust-lang/rust-analyzer/issues/3107), 75 votes.
- **Old errors stay** on screen until the next check ends. If you type above them, their lines are off. The client has to shift or fade them. [inference]
- The same error came four times in one answer (why was not looked into; probably once per build target). The client has to remove doubles. [tried]

## Rename

### What it gets right [tried]

- All uses in other files, other crates of the workspace, examples, integration tests and `#[cfg(test)]`.
- Arguments of macros (`assert_eq!(compute(1), 2)`).
- Names inside format strings: `"{total:?}"` changes with the variable, and you can start the rename from inside the string.
- A trait method: the trait, every `impl`, every call. Also when started from the `impl`.
- A field: `Point { width }` becomes `Point { wide: width }`, and constructor arguments of the same name follow (`new(width)` becomes `new(wide)`).
- A name that a macro makes from its argument, if you rename it at the argument.
- A local that would clash with another: the edit comes with a warning, "This rename will change the program's meaning". Only for locals. [source: `rename_conflicts` is called only for locals](https://github.com/rust-lang/rust-analyzer/blob/7a25ec2e3a7927483fe7a61937c6dbc4c47ed87c/crates/ide-db/src/rename.rs)

### What it misses

| Case | What happens | Proof |
|---|---|---|
| Use inside a `macro_rules!` body (`$crate::compute($x)`) | not renamed, **the code stops compiling** | [tried] |
| Doc links (``[`compute`]``) and code in doc comments | not renamed, dead link | [tried]; open: [18703](https://github.com/rust-lang/rust-analyzer/issues/18703), [8242](https://github.com/rust-lang/rust-analyzer/issues/8242), [9573](https://github.com/rust-lang/rust-analyzer/issues/9573) |
| Plain comments and strings | not renamed | [tried]; open: [12583](https://github.com/rust-lang/rust-analyzer/issues/12583) |
| Code switched off by `cfg`, in a file that is read | functions, types and constants **are** renamed; fields and methods are **not** | [tried] |
| A whole file switched off (`#[cfg(windows)] mod win;`) | nothing in it is renamed | [tried] |
| Renaming a function to a name that already exists | no warning at all | [tried] |
| Same name as a type and a function, or as a module and a constant | shared `use` line is changed, the other one breaks | open: [18892](https://github.com/rust-lang/rust-analyzer/issues/18892), [8140](https://github.com/rust-lang/rust-analyzer/issues/8140) |
| Names glued together by `paste!` | not renamed | open: [17204](https://github.com/rust-lang/rust-analyzer/issues/17204) |
| `Foo { field }` inside a macro call | shorthand not expanded | open: [23551](https://github.com/rust-lang/rust-analyzer/issues/23551) |
| `use x as y` | cannot rename the alias `y` | [source], open: [5671](https://github.com/rust-lang/rust-analyzer/issues/5671) |
| Tuple fields, the crate itself, names from a library, names written inside a macro body | refused with an error | crate [tried], rest [source] |
| A method renamed so that it hides a trait method | the call may go elsewhere | [23889](https://github.com/rust-lang/rust-analyzer/issues/23889), closed 2026-12-23 |

A maintainer on switched-off code: "This is expected, and kinda not a bug. r-a cannot analyze cfg'ed out code." ([19999](https://github.com/rust-lang/rust-analyzer/issues/19999), 2025-06-14). The trial above shows it now does part of it, by name.

**Other projects:** rust-analyzer only knows what is loaded. A second project that uses your crate is not touched. [inference]

## Renaming and moving files

There are two ways in, and they do different halves of the job. [tried] and [source](https://github.com/rust-lang/rust-analyzer/blob/7a25ec2e3a7927483fe7a61937c6dbc4c47ed87c/crates/rust-analyzer/src/handlers/request.rs#L774)

1. **Rename the word** in `mod plain;`: `textDocument/rename` gives the file move and the text edits.
2. **Rename the file**: `workspace/willRenameFiles` gives only the text edits; the editor moves the file.

**The trap:** if the client says it supports `willRename`, way 1 returns *only* the file move and drops all text edits. It expects the client to then ask way 2. A client that says it and forgets to ask breaks the project. [tried]

| Move | Result [tried] |
|---|---|
| `plain.rs` to `simple.rs` | `mod` line, all `use` paths and full paths fixed. Doc links not |
| folder `old/` with `mod.rs` to `older/` | fixed |
| `named.rs` to `titled.rs`, when a folder `named/` exists too | text fixed, but **the client must move the folder itself** |
| folder `named/` alone, when the module is `named.rs` | **nothing** |
| `plain.rs` to `shapes/plain.rs` (another folder) | **nothing**. The code says "Limit to single-level moves for now" |
| folder into another folder | **nothing** |
| `named.rs` to `named/mod.rs`, or back | nothing, and nothing is needed. Assists do this move: `move_to_mod_rs`, `move_from_mod_rs` |
| file behind `#[path = "odd.rs"]` | the module name changes, **the path does not**: broken. Open: [15190](https://github.com/rust-lang/rust-analyzer/issues/15190) |

Moving a module to another folder has been asked for since 2021: [8872](https://github.com/rust-lang/rust-analyzer/issues/8872), open. Moving one item to another file since 2019: [2178](https://github.com/rust-lang/rust-analyzer/issues/2178), open, 104 votes. So "changing folder structure with zero hassle" **does not exist in rust-analyzer**. Strata has to build it.

What it does have for structure, as assists: `move_module_to_file` (inline `mod x { }` to its own file), `extract_module` (selection to a new module, with imports and visibility), `move_to_mod_rs`, `move_from_mod_rs`. There is no way back from file to inline module ([11463](https://github.com/rust-lang/rust-analyzer/issues/11463), open).

## Speed and memory

### Measured on a copy of Strata [tried]

14,251 lines, 298 packages in `Cargo.lock`, 32 threads, other work running at the same time. The edited file has 709 lines. One machine, one project: a hint, not a benchmark.

| What | Time |
|---|---|
| Start until ready, first time (runs build scripts, builds macros) | 12.9 s |
| Start until ready, second time | 2.9 s |
| Memory when ready / at the end | 2.4 GB / 2.6 GB, plus about 60 MB for each of 2 macro helpers |
| Colours of a whole file, first time / unchanged | 380 ms / 30 ms |
| Colours after an edit inside a function | 46 ms (worst 58) |
| Colours after adding a function | 90 ms (worst 125) |
| Its own error check after an edit / after adding a function | 5 ms / 20 ms |
| Completion after `.` (181 answers) | 30 ms; the first one about 280 ms |
| Inlay hints for the whole file | 20 ms |
| Uses of a function / rename | 14 ms / 1 ms |
| Outline of the file | 2 ms |

`research/03` listed the time after a save as "not measured". This answers it.

### Other projects

- The project measures itself on every change. On 2026-12-25, checking *everything* in ripgrep 13 took 247 MB and 8.7 s; its own code 1,312 MB and 54 s. This is a full batch run, not an editor start. [metrics](https://rust-analyzer.github.io/metrics/), [raw data](https://github.com/rust-analyzer/metrics)
- Memory was cut a lot around new year 2026: its own code went from 2,343 MB (Dec 2025) to 1,391 MB (Jan 2026). Same data. **Memory complaints from 2025 are partly out of date.**
- Zed's code: 12 GB when idle, 16 GB at the peak. [claim, 2025-10](https://github.com/rust-lang/rust-analyzer/discussions/20871)
- A workspace with 830 dependencies: 13 GB, "quite typical for a workspace that big". [claim, 2025-09](https://users.rust-lang.org/t/rust-analyzer-using-13-gib/133914)
- 75,000 lines: 2 to 3 minutes at each start. [claim, 2025-03](https://github.com/rust-lang/rust-analyzer/issues/4712)

### No cache on disk

[4712](https://github.com/rust-lang/rust-analyzer/issues/4712), open since 2020, 179 votes. No saving code was found in the source read here. Every start is from zero. What helps today: keep the process alive after the window closes; share one process between windows ([22765](https://github.com/rust-lang/rust-analyzer/issues/22765), open); turn off "cache priming" (starts sooner, the first question is slower).

For Strata this means: **show the map from Strata's own cache at once, and let rust-analyzer arrive a few seconds later.** [inference]

## Editing over LSP

- **Changes** go as small pieces (`didChange`, incremental) with a version number. rust-analyzer puts them on top of the disk file. Questions about other files see the unsaved text too: a rename in an unsaved file gave the right places, with `version: 2` for that file and no version for files that are not open. [tried]
- **It trusts the client.** If the client's text and its copy ever differ, all places are wrong from then on, silently. [inference]
- **An edit cancels questions in flight.** There are two groups: [source](https://github.com/rust-lang/rust-analyzer/blob/7a25ec2e3a7927483fe7a61937c6dbc4c47ed87c/crates/rust-analyzer/src/main_loop.rs)
  - *Asked again by the server itself:* completion, colours, outline, folding, `willRenameFiles`. The answer is for the **newer** text. The code notes this can make it stale.
  - *Given back as an error* (`-32801`; for its own errors `-32802` "ask again"): hover, definition, references, **rename**, assists, hints, call hierarchy.
  - Strata's client already asks again on these codes.
- **Files changed from outside** (git, another editor): seen after 0.15 s, if the client does not claim to watch files itself. Then rust-analyzer watches. [tried]
- **A new file** is unknown to Rust until a `mod` line exists. rust-analyzer says so (`unlinked-file`) and offers "Insert `mod square;`", also as `pub` and `pub(crate)`, in the right parent file. [tried] This is exactly "add a file and it becomes a box".
- **Edits come back as data.** The client must apply them to open files, to closed files on disk, and do the file moves. All of it should be one undo step. rust-analyzer has no undo.
- **Every rename answer carries a note "Edit outside of the workspace"**, even if nothing is outside. Look at the note on each single edit, not at the list. [tried]
- **Cursor places in assists** (`$0`) come only if the client says it knows `snippetTextEdit`. [source]
- **Cargo's lock:** by default its `cargo check` and yours block each other. "More than 35%" of people in a 2025 survey called this a big problem. [survey](https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results). Strata already gives it its own target folder.
- **Several projects:** one process can hold many (`workspaceFolders`, `linkedProjects`). Features and targets are one setting for all of them ([18114](https://github.com/rust-lang/rust-analyzer/issues/18114), [10021](https://github.com/rust-lang/rust-analyzer/issues/10021), open). So code for another system stays grey.
- **Safety:** opening a project runs its build scripts and macros. "rust-analyzer assumes that all code is trusted". [docs](https://rust-analyzer.github.io/book/security.html). Strata's careful mode turns both off; names made by those macros are then missing.

## Library (`ra_ap_*`) or LSP

`research/03` has the costs: a new version each week (0.0.373 on 2026-12-21), no promise of stability, needs Rust 1.98, 33 extra packages. New for an IDE:

| | LSP (as now) | Library |
|---|---|---|
| Rename, assists, completion, hints | all | the same code |
| Extra data | - | read/write per use for all files, type of any expression, syntax tree with meaning |
| A crash in it | its own process dies, Strata lives | Strata dies with it. 54 open issues are marked as crashes ([list](https://github.com/rust-lang/rust-analyzer/issues?q=is%3Aopen+label%3AI-panic)) |
| Memory after closing | given back at once | must be managed |
| Project loading, file watching, `cargo check`, asking again | done for you | write it yourself |
| Newer rust-analyzer | swap one file | change code |
| Cost of talking | measured above: small | none |

**Stay with LSP.** [inference] Look at the library again only for one thing LSP cannot answer.

## What people complain about

1. **Start time and memory**, above. The 2025 survey got "many reports of Rust Analyzer's performance and memory usage being a limiting factor". A third of those who use inline errors call waiting for them a big blocker. [survey](https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results)
2. **Errors only after saving** ([3107](https://github.com/rust-lang/rust-analyzer/issues/3107)).
3. **False errors around macros.** The code compiles, the editor is red.
4. **Import handling**: the most wanted open issue ([5131](https://github.com/rust-lang/rust-analyzer/issues/5131)).
5. **No moving of code** ([2178](https://github.com/rust-lang/rust-analyzer/issues/2178), [8872](https://github.com/rust-lang/rust-analyzer/issues/8872)).
6. **Weak help inside macros** ([12524](https://github.com/rust-lang/rust-analyzer/issues/12524)).
7. **Cargo and the editor block each other.**
8. **Loading without internet can fail** ([12499](https://github.com/rust-lang/rust-analyzer/issues/12499), open; being fixed for the standard library).

1,729 issues were open on 2026-12-26.

## What Strata should take from this

### Must have

| What | Why | How hard |
|---|---|---|
| Keep one rust-analyzer alive per open project, fed with every edit | without it nothing below works. Today Strata closes it after reading | medium: the client exists, it needs a life of its own beside the window |
| One place that applies edits: many files, moves, one undo step | rename, assists and moves all end here | **the hardest part.** Get it right first |
| Rename, **plus a second look** | show what the engine misses: search the old name in macro bodies, doc links, comments, strings, switched-off files. List them, let the user tick. Then run `cargo check` | easy to medium |
| Move a file or folder on the map | nobody offers this in rust-analyzer, and dragging a box is the natural way to do it. The list of places is there: `references` on the module gives every `use` and path. Strata rewrites the paths, the `mod` lines, `super::` inside the moved file, and visibility. Then check | hard, but the best reason to use Strata as an IDE |
| New file: offer `mod x;` | already made by rust-analyzer | easy |
| Colours, completion, hover, signature help, quick fixes | the least people expect from an IDE | medium, mostly drawing |
| Errors from both sources, `cargo check` shortly after typing stops | needs saving by itself, or borrow errors come late | easy, but automatic saving is a choice for the owner |
| Own cache for the map, shown before rust-analyzer is ready | 3 to 13 s of waiting, more on big projects | medium |

### Great

| What | Why | How hard |
|---|---|---|
| Assists offered at the thing itself (extract, inline, make a function, fill the match) | the computer does the typing | easy once edits work |
| Closure captures as a hint | shows which values a closure holds, and how | easy |
| Left-out lifetimes, and adjustments for one function on request | direct help with borrowing. Always on would be noise | easy |
| Memory layout inside a type's box | size and gaps, only when asked | easy |
| Expand a macro in place | shows what the code really is | easy |
| Run button for tests and `main` | the command is ready-made | easy |
| Replace by structure | safer than text replace over a project | medium: needs a preview |

### Skip

| What | Why |
|---|---|
| The library route | weekly breakage, crashes take Strata down, little gain |
| Implicit drop hints | wrong for moved values. A borrow helper must not teach wrong things |
| `experimental` errors as red marks | false alarms. `cargo check` says it 0.7 s later. Soft marks at most |
| Interpret function | experimental; a normal test run is clearer |
| Code lens lines ("3 references" above each function) | the map shows this already |
| Showing all 169 assists | show the few that fit the place |
| MIR, HIR and syntax tree views | made for its own developers |

**For the borrow helper:** rust-analyzer cannot be its source. It knows types, captures and the added `&mut`, but not how long a borrow lives. That has to come from the compiler. [inference]

## Traps

- **Do not claim `willRename` and then forget to ask.** Renaming a module then returns only the file move, and the `use` lines stay old.
- **Do not promise a perfect rename.** `$crate::compute($x)` in a macro stays old, and the build breaks.
- **Renaming to a name that is taken gives no warning.** Tried with a function; the code warns only for locals. Check it yourself.
- **Renaming the word in `mod x;` behind `#[path]`** renames the file and leaves the path. Broken.
- **`cargo check` on unsaved text** answers for the old text, and looks fine.
- **An answer may be for newer text than you asked about.** Keep the version you had, and compare.
- **One edit cancels rename and assists.** Do not let a blinking or automatic edit run at the same time.
- **Automatic saving starts a check each time.** Wait until typing stops.
- **Several projects open = several GB each.** Close the engine of a project nobody looks at.
- **Opening a stranger's project runs its code.** Keep the careful mode when Strata becomes an IDE.
- **Old posts are wrong often.** Borrow checking, memory and switched-off code all changed in 2025 and 2026.

## Not confirmed

- Start time and memory on a really large project. Only other people's numbers.
- Moving a file with `references` as the list of places: the list was tried, the rewriting was not.
- Rename across a second project on disk, and `paste!`: from reading and issues, not tried.
- How often its own errors are wrong. Issues show that it happens, not how often.
- Whether anybody is working on the disk cache now.
- Assists: names and descriptions were read; only a few were run.
