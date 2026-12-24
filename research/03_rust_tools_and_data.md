# Rust code maps: existing tools, and where better data can come from

Seen on 2026-12-24. Star, install and download numbers are from that day.

How to read this:

- **[source]** = read in the tool's own code, at the commit in the link. The tool was not run.
- **[claim]** = what the maker says (README, docs, paper). Not checked further.
- **[inference]** = a conclusion drawn here from the facts above it.
- "not confirmed" = no proof was found.

## Short version

1. **Read/write on fields.** rust-analyzer knows it, but its SCIP output drops it. Its own rule is also weak: only "the name is inside the left side of an `=` or `+=`" counts as a write. `self.items.push(x)` and `&mut self.items` count as reads. For a useful answer, join three signals: assignment, `&mut`, and "the called method takes `&mut self`". rust-analyzer gives the third one per file, as the `mutable` tag on method names in its semantic tokens.
2. **Tuple fields.** SCIP does report uses of `self.0` for tuple structs, as `Type#0.`. It never writes a definition for it, because the field has no name to point at. The fix is to join on the symbol text and count to the Nth field with `syn`. Strata already links these this way. Fields of plain tuples like `(a, b).0` have no symbol at all.
3. **Updates after a save.** `rust-analyzer scip` always starts from zero and cannot do a part of a project. A process that stays alive can reuse work. Two ways: talk LSP to a running rust-analyzer (stable protocol), or link the `ra_ap_*` crates (more data, API breaks often).
4. **Exact trait dispatch** needs the compiler and nightly, and even then a `dyn Trait` call has no single answer.
5. No tool checked here shows struct fields with their reads and writes across a whole project. (RustRover could not be confirmed either way.)

---

# Part A. Tools

## 1. Crabviz

- **Shows:** a call graph for chosen files, or for one function and everything that calls it or that it calls. Also "implements" lines. [claim] [README](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/README.md)
- **Data:** the editor's language server. It asks for document symbols, then call hierarchy for every function, then implementations for every trait. So for Rust it is as exact as rust-analyzer's call hierarchy. [source] [generator.ts](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/editors/code/src/generator.ts)
- **Fields and variants:** left out in its filtered view. Fields stay only when the parent is an interface. Constants and enum members are dropped. [source] [lang/mod.rs](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/core/src/lang/mod.rs), [lang/rust.rs](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/core/src/lang/rust.rs)
- **Trait calls:** a line to whatever call hierarchy returns, plus separate implementation lines. [source] [generator/mod.rs](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/core/src/generator/mod.rs)
- **Tests:** a module is dropped only if its name is exactly `tests`. [source] [lang/rust.rs](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/core/src/lang/rust.rs)
- **Drawing:** one table per file, inside boxes per folder, laid out left to right by Graphviz compiled for the browser (`@viz-js/viz`). [source] [graphviz.ts](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/webview-ui/src/graph/graphviz.ts), [package.json](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/webview-ui/package.json)
- **Interactions:** click to highlight, fade unrelated files, collapse files to see file-to-file links, search, go to definition, save as HTML or SVG. [claim] [changelog](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/editors/code/CHANGELOG.md)
- **Status:** 0.5.0, 2025-08-24. Last commit 2026-08-22. 1,418 stars. 25,046 VS Code installs. AGPL-3.0 ([LICENSE](https://github.com/chanhx/crabviz/blob/63736c7f64a07315ffdfa4551d844500c9d82bba/LICENSE)): do not copy its code without checking that licence. [repo](https://github.com/chanhx/crabviz), [marketplace](https://marketplace.visualstudio.com/items?itemName=chanhx.crabviz)

## 2. crabmap

- **Shows:** a graph of modules, types, functions, methods and fields, made mainly for AI agents, with a web page. [claim] [README](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/README.md)
- **Data:** three layers. First `syn`. Then rust-analyzer over LSP (document symbols and outgoing calls). Then, if asked, compiler MIR text. Each line in the graph stores its source (`ast`, `rust_analyzer`, `mir`, `inferred`) and how sure it is (`definite`, `confirmed`, `inferred`, `possible`). [source] [model.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/model.rs), [enrichment.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/semantic/enrichment.rs), [mir.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/mir.rs)
- **Limit to know:** the rust-analyzer step covers only the first 200 functions by default. [source] [cli.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/cli.rs)
- **Fields:** named struct fields are nodes of their own. There is no "reads field" or "writes field" line kind. [source] [index.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/analyzer/index.rs), [model.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/model.rs)
- **Trait calls:** a trait method gets a red dashed "possible dispatch" line to every implementation of the same name. [source] [builder.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/analyzer/builder.rs), colours in [web/AGENTS.md](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/web/AGENTS.md)
- **MIR:** runs `cargo rustc` with `RUSTC_BOOTSTRAP=1` to get nightly output from a stable compiler. [source] [mir.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/mir.rs)
- **Drawing:** force layout in the browser. Its own notes warn that 200+ nodes may lag, and that each redraw rebuilds everything. [claim] [web/AGENTS.md](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/web/AGENTS.md)
- **Updates:** `serve --watch` compares file times and indexes everything again. [source] [indexing.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/web/indexing.rs)
- **Status:** 0.3.1, 2026-05-30. 2 stars, 138 downloads. MIT. [crates.io](https://crates.io/crates/crabmap)

## 3. cargo-modules

- **Shows:** a text tree of modules and items (`structure`), a dependency graph (`dependencies`), and source files nobody includes (`orphans`). [claim] [README](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/README.md)
- **Data:** the `ra_ap_*` crates, in-process. Pinned to one exact version (`=0.0.358`; one old leftover is at `=0.0.241`). [source] [Cargo.toml](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/Cargo.toml)
- **Fields and variants:** fields are not nodes. A struct gets a "uses" line to each field's type. Functions get lines from their parameter and return types only; function bodies are not read, so there is no call graph. [source] [graph/builder.rs](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/src/graph/builder.rs)
- **Impl functions:** listed under the type in the tree. [source] [tree/builder.rs](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/src/tree/builder.rs)
- **Tests:** off unless `--cfg-test`; test items are then marked. [claim] [README](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/README.md)
- **Drawing:** Graphviz DOT, `neato` by default. Colour shows visibility: green `pub`, yellow `pub(crate)`, orange `pub(in path)`, red private. `--acyclic` fails and prints the loop. No interaction. [claim] [README](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/README.md)
- **Status:** 0.28.0, 2026-10-18. 1,300 stars, 267,223 downloads. MPL-2.0. The most downloaded crate here that draws a crate's insides. [crates.io](https://crates.io/crates/cargo-modules)

## 4. cargo-arc

- **Shows:** crates and modules as an indented tree, with arcs on the right for `use` links. Also a "hotspot" map: lines of code times number of commits. And a rule checker for CI. [claim] [README](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/README.md)
- **Data:** `syn` plus walking the files. rust-analyzer is an optional build feature. The project moved away from it: "from over 50s to approximately half a second, with byte-identical SVGs". [claim] [decision 013](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/adr/013-syn-as-primary-analysis-backend.md)
- **Level of detail:** modules only. It lists which names cross a link and at which `file:line`. No fields, no calls. [claim] [ARC_DIAGRAM.md](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/ARC_DIAGRAM.md)
- **Macros and cfg:** `mod` lines inside a macro call are missed. `cfg` is not evaluated. [claim] [README](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/README.md)
- **Tests:** test links are a separate kind of link, not a flag, so they can be filtered and styled. [claim] [decision 018](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/adr/018-edge-context-enum.md)
- **Drawing:** its own layout. Same input gives the same picture. [claim] [decision 001](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/adr/001-deterministic-tree-layout.md)
- **Interactions:** collapse a node and its arcs merge into one summary arc. Hover shows details in a side panel; a click pins it. They replaced tooltips with this panel because tooltips vanish while you read. [claim] [decision 016](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/adr/016-sidebar-replaces-tooltip.md)
- **While editing:** it follows the file open in the editor. On save it recomputes and keeps the view. If a file does not parse, it keeps the last picture and names the file. [claim] [ARC_DIAGRAM.md](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/ARC_DIAGRAM.md)
- **Status:** 0.6.2, 2026-10-08. 36 stars, 1,576 downloads. MIT or Apache-2.0. [crates.io](https://crates.io/crates/cargo-arc)

## 5. coviz

- **Shows:** a call graph of Go or Rust functions. [claim] [README](https://github.com/christiandoxa/coviz/blob/a884afd70c99a54074bde9372a0f4f386859423b/README.md)
- **Data:** tree-sitter plus name guessing. A call `x.new()` links to the first function found with the name `new`, anywhere. [source] [analyzer.rs](https://github.com/christiandoxa/coviz/blob/a884afd70c99a54074bde9372a0f4f386859423b/src/analyzer.rs)
- **Types and fields:** not collected. Only functions and calls exist in its model. [source] [model.rs](https://github.com/christiandoxa/coviz/blob/a884afd70c99a54074bde9372a0f4f386859423b/src/model.rs)
- **Tests:** skips test files and `#[cfg(test)]` in quick mode unless asked. [claim] [README](https://github.com/christiandoxa/coviz/blob/a884afd70c99a54074bde9372a0f4f386859423b/README.md)
- **Drawing:** Graphviz for small graphs, its own canvas for large ones. Minimap, side panel with source, callers and callees, file filters, layout presets, shortcuts. [claim] [README](https://github.com/christiandoxa/coviz/blob/a884afd70c99a54074bde9372a0f4f386859423b/README.md)
- **Status:** 0.1.0 on crates.io, 2026-05-13 (repository says 0.2.0). 1 star, 42 downloads. Apache-2.0. [crates.io](https://crates.io/crates/coviz)

## 6. code-graph-cli (code-graph-ai)

- **Shows:** a graph of files and symbols for five languages, for AI agents, with an optional web page. [claim] [README](https://github.com/MonsieurBarti/code-graph-ai/blob/c39889c5b10b7d78aff5b1dcbe9f66fd2ee5bcf9/README.md)
- **Data:** tree-sitter plus names. A call becomes a line only if exactly one symbol in the project has that name; otherwise it is dropped without a word. The line starts at the file, not at the calling function. [source] [resolver/mod.rs](https://github.com/MonsieurBarti/code-graph-ai/blob/c39889c5b10b7d78aff5b1dcbe9f66fd2ee5bcf9/src/resolver/mod.rs)
- **Fields:** the Rust queries collect structs and enums. No Rust field or variant query was found. [source] [symbols.rs](https://github.com/MonsieurBarti/code-graph-ai/blob/c39889c5b10b7d78aff5b1dcbe9f66fd2ee5bcf9/src/parser/symbols.rs)
- **Updates:** really incremental. It removes one file from the graph, parses it, adds it back, and retries links that had failed. Config or crate-root changes cause a full rebuild. [source] [incremental.rs](https://github.com/MonsieurBarti/code-graph-ai/blob/c39889c5b10b7d78aff5b1dcbe9f66fd2ee5bcf9/src/watcher/incremental.rs)
- **Drawing:** WebGL (`sigma`) with a force layout tuned by graph size. [source] [layout.ts](https://github.com/MonsieurBarti/code-graph-ai/blob/c39889c5b10b7d78aff5b1dcbe9f66fd2ee5bcf9/web/src/lib/graph/layout.ts)
- **Status:** 3.0.3, 2026-03-15. 14 stars, 458 downloads. MIT. [crates.io](https://crates.io/crates/code-graph-cli)

## 7. cargo-callgraph (the 2026 crate)

- **Shows:** a call graph of all workspace crates, as JSON or DOT, plus questions like "what calls this". [claim] [README](https://docs.rs/crate/cargo-callgraph/0.1.0/source/README.md)
- **Data:** `ra_ap_*` crates in-process, pinned to `=0.0.334`. It calls rust-analyzer's `outgoing_calls` for each function, and `goto_implementation` for trait methods. [source] [collector.rs](https://docs.rs/crate/cargo-callgraph/0.1.0/source/src/collector.rs), [resolve.rs](https://docs.rs/crate/cargo-callgraph/0.1.0/source/src/resolve.rs)
- **Trait calls:** one line to the trait method (`TraitDefCall`) and one to each implementation (`StaticTraitCall`). Same idea as Strata. [source] [collector.rs](https://docs.rs/crate/cargo-callgraph/0.1.0/source/src/collector.rs)
- **Gap:** it starts from free functions only. A method shows up only if something reachable calls it. [source] [collector.rs](https://docs.rs/crate/cargo-callgraph/0.1.0/source/src/collector.rs)
- **Bug to learn from:** the disk cache is checked only against the time of `Cargo.toml`. Editing a `.rs` file does not make the cache old. [source] [cache.rs](https://docs.rs/crate/cargo-callgraph/0.1.0/source/src/cache.rs)
- **Status:** 0.1.0, 2026-06-04. 212 downloads. AGPL-3.0-or-later. The repository link gives "not found"; the source was read from the published crate. [crates.io](https://crates.io/crates/cargo-callgraph)
- **Older tool with the same name:** built on compiler internals of nightly 2021-02-16, last commit 2022-05-20, 80 stars. It shows what happens to tools tied to one nightly. [source] [toolchain file](https://github.com/robinmoussu/cargo-callgraph/blob/d46ecd147316f4b8311786969a5fdb17f22cfa71/rust-toolchain)

## 8. dep_graph_rs

- **Shows:** links between modules or files of one crate, from `use crate::...` lines only. [claim] [README](https://github.com/pseitz/dep_graph_rs/blob/5aaca2729316806b0d443a2291170a8d4c545d5b/README.md)
- **Data:** `syn`. Paths written in full without a `use` are not covered by that description. `*` imports are on its to-do list. [claim] [README](https://github.com/pseitz/dep_graph_rs/blob/5aaca2729316806b0d443a2291170a8d4c545d5b/README.md)
- **Drawing:** DOT, grouped by root module. No interaction.
- **Worth noting:** a small query language, e.g. `source:*agg* AND destination:*segment*`, with `a->b` as a short form. [source] [query.rs](https://github.com/pseitz/dep_graph_rs/blob/5aaca2729316806b0d443a2291170a8d4c545d5b/src/query.rs)
- **Status:** 0.2.0, 2025-07-20. 39 stars, 2,106 downloads. MIT. [crates.io](https://crates.io/crates/dep_graph_rs)

## 9. rust_code_visualizer

- **Shows:** structs and enums, and which one holds which. One of the few that read fields and variants. [source] [structures.rs](https://github.com/dmitriiStepanidenko/RustCodeVisualizer/blob/aa5d969d94903961cb94f3cea19e4184e9c880c9/src/structures.rs)
- **Data:** `syn`, type names compared as text. Functions and impls are not in its model. [source] [structures.rs](https://github.com/dmitriiStepanidenko/RustCodeVisualizer/blob/aa5d969d94903961cb94f3cea19e4184e9c880c9/src/structures.rs)
- **Drawing:** DOT. [claim] [README](https://github.com/dmitriiStepanidenko/RustCodeVisualizer/blob/aa5d969d94903961cb94f3cea19e4184e9c880c9/README.md)
- **Status:** 0.1.2, 2023-04-26, no change since. 8 stars, 4,190 downloads. MIT. [crates.io](https://crates.io/crates/rust_code_visualizer)

## 10. cargo-depgraph

- **Shows:** which crates depend on which. Nothing inside a crate. [claim] [README](https://git.sr.ht/~jplatte/cargo-depgraph)
- **Data:** `cargo metadata`. Colours and dash styles separate normal, dev, build, optional and target-only links. [claim] [README](https://git.sr.ht/~jplatte/cargo-depgraph)
- **Status:** 1.6.0, 2023-12-07. Last commit 2025-06-27. 57,827 downloads. The GitHub copy is archived (222 stars). GPL-3.0-or-later. [crates.io](https://crates.io/crates/cargo-depgraph)

## 11. codetwin

- **Shows today:** Markdown pages with the workspace's crates and their local dependencies. Its README says the source parsing drivers "emit empty models". [claim] [README](https://github.com/carlosferreyra/codetwin/blob/3468940683093000b76ceb82090dc65fdd8c44a1/README.md)
- **Data:** `cargo metadata`. [claim] [README](https://github.com/carlosferreyra/codetwin/blob/3468940683093000b76ceb82090dc65fdd8c44a1/README.md)
- **Status:** 0.1.10 on crates.io, 2026-02-08; being rewritten (last commit 2026-11-19). 0 stars, 235 downloads. MIT. [crates.io](https://crates.io/crates/codetwin)
- Not useful as a model yet.

## 12. skelecode

- **Shows:** types with their fields, variants, methods and calls, in a terminal tree. Exports text for AI tools and linked notes for Obsidian. [claim] [README](https://github.com/gianglaodai/skelecode/blob/650d4b00cde1c627399e2704a38c460f8c3a51a8/README.md)
- **Data:** tree-sitter plus rules: `self` is the current type; `self.x` is the written type of field `x`; a parameter is its written type; then imports. Anything else stays unresolved. [source] [resolver/mod.rs](https://github.com/gianglaodai/skelecode/blob/650d4b00cde1c627399e2704a38c460f8c3a51a8/src/resolver/mod.rs)
- **Fields versus functions:** separate lists per type (`fields`, `enum_variants`, `methods`). [source] [parser/rust.rs](https://github.com/gianglaodai/skelecode/blob/650d4b00cde1c627399e2704a38c460f8c3a51a8/src/parser/rust.rs)
- **Status:** 1.0.0, 2026-04-10. 0 stars, 25 downloads. MIT. [crates.io](https://crates.io/crates/skelecode)

## 13. ast-flow

- **Not a Rust map.** It is written in Rust but reads only C and C++. [claim] [README](https://github.com/jyf111/ast-flow/blob/c854870d2f5f64dac5d0f8832479e0568c52ae3e/README.md), [source] only the C++ grammar is a dependency: [Cargo.toml](https://github.com/jyf111/ast-flow/blob/c854870d2f5f64dac5d0f8832479e0568c52ae3e/Cargo.toml)
- Last commit 2023-11-29. 2 stars. Not on crates.io. No licence file found.

## 14. rust-analyzer's own views

- **Crate graph:** workspace crates and their links, drawn by Graphviz. Crates only, no modules or functions. [source] [view_crate_graph.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/view_crate_graph.rs)
- **Call hierarchy.** Two directions, and they do not use the same rule. [source] [call_hierarchy.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/call_hierarchy.rs)
  - *Incoming* = every place the function's name is used inside another function. So `list.map(foo)` counts as a caller of `foo`.
  - *Outgoing* = only real call expressions in the body, including closures inside it. So `list.map(foo)` is not an outgoing call to `foo`. Macro calls are not followed as calls.
- **References:** can leave out imports and tests. [source] [references.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/references.rs). With the cursor on the `{` or `(` of a struct, it lists only the places that build one. [source] [references.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/references.rs)
- **Document symbols:** structs with named fields, enums with variants, and each `impl` as its own node next to the type. Tuple fields are not listed. `// region:` comments become nodes. [source] [file_structure.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/file_structure.rs)
- **Memory layout:** size, alignment and offset of every field, nested. [source] [view_memory_layout.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/view_memory_layout.rs), [LSP extension](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/docs/book/src/contributing/lsp-extensions.md)
- **Status:** release 2026-12-21, weekly. 17,162 stars. MIT or Apache-2.0. [releases](https://github.com/rust-lang/rust-analyzer/releases)

## 15. RustRover (closed source)

- **Call hierarchy:** new in 2026.1. It "distinguishes between trait method calls and calls to concrete implementations". [claim] [release post](https://blog.jetbrains.com/rust/2026/03/30/whats-new-in-rustrover-2026-1/)
  - Callers and callees in two tabs; tabs can be pinned; export to text. [claim] [help page](https://www.jetbrains.com/help/rust/viewing-structure-and-hierarchy-of-the-source-code.html)
- **Structure view:** sort by name or visibility, type to narrow. Changed names are blue and new names green, from version control. [claim] [help page](https://www.jetbrains.com/help/rust/viewing-structure-of-a-source-file.html)
- **Diagrams:** the help page describes only general settings, database columns and query plans. A diagram of Rust types or modules is not confirmed. [help page](https://www.jetbrains.com/help/rust/diagrams.html)
- **Read/write in Find Usages for Rust:** not confirmed.
- **Engine:** its own, not rust-analyzer. It keeps small "stubs" with only declarations and signatures, and skips function bodies while indexing. [claim] [post](https://blog.jetbrains.com/rust/2026/05/29/how-rust-ides-understand-code/)

## 16. Flowistry

- **Shows:** click a variable; code that cannot affect it, or be affected by it, fades out. One function at a time. [claim] [README](https://github.com/willcrichton/flowistry/blob/693ceda925bd1d39d8de413ce239cfa6a87bb665/README.md)
- **Data:** the compiler's MIR, through nightly internals. Each change to a place is marked `Definitely` (`x = y`) or `Possibly` (`f(&mut x)`). [source] [mutation.rs](https://github.com/willcrichton/flowistry/blob/693ceda925bd1d39d8de413ce239cfa6a87bb665/crates/flowistry/src/infoflow/mutation.rs)
- **Precision:** uses only the signature of called functions. The paper reports the same result as whole-program analysis in 94% of cases. [claim] [paper](https://arxiv.org/abs/2111.13662)
- **Limits:** misses changes through `Arc<Mutex<T>>` copies; closures are analysed apart; up to 15 seconds for a large function. [claim] [README](https://github.com/willcrichton/flowistry/blob/693ceda925bd1d39d8de413ce239cfa6a87bb665/README.md)
- **Status:** 0.5.44, 2025-09-23. The README still says Rust 1.73 is the newest supported, while the repository pins nightly-2026-05-01. 3,082 stars, 7,412 VS Code installs. MIT. [repo](https://github.com/willcrichton/flowistry), [marketplace](https://marketplace.visualstudio.com/items?itemName=wcrichton.flowistry)

## 17. Aquascope

- **Shows:** for small teaching programs: which permissions (read, write, own) each path has at each line, and stack and heap pictures of a real run. [claim] [README](https://github.com/cognitive-engineering-lab/aquascope/blob/f2d0a06034b86765a91f10b7c8e40ec31ecb87a6/README.md), [paper](https://arxiv.org/abs/2309.04134)
- **Data:** borrow checker results, plus an interpreter based on Miri. [source] [analysis/](https://github.com/cognitive-engineering-lab/aquascope/tree/f2d0a06034b86765a91f10b7c8e40ec31ecb87a6/crates/aquascope/src/analysis), [interpreter/](https://github.com/cognitive-engineering-lab/aquascope/tree/f2d0a06034b86765a91f10b7c8e40ec31ecb87a6/crates/aquascope/src/interpreter). Nightly.
- **Use:** blocks inside an mdBook. Not a project map.
- **Status:** mdbook-aquascope 0.4.0, 2026-05-04. 3,236 stars. MIT. [crates.io](https://crates.io/crates/mdbook-aquascope)

## 18. RustViz

- **Shows:** source on the left, and one vertical line per variable on the right, with events for move, borrow and end of life. For short programs. [claim] [README](https://github.com/rustviz/rustviz/blob/bb6a82c36f52ae85ffdddf5153ccae6f40d073e1/README.md)
- **Data:** version 1 needed notes written by hand in the source. Version 2 reads the compiler (nightly-2026-05-01). The makers list drawings known to be wrong. [claim] [README](https://github.com/rustviz/rustviz/blob/bb6a82c36f52ae85ffdddf5153ccae6f40d073e1/README.md)
- **Worth noting:** they test pictures against the compiler. They insert a use of the variable, compile, and check that success or failure matches the drawing. [claim] [README](https://github.com/rustviz/rustviz/blob/bb6a82c36f52ae85ffdddf5153ccae6f40d073e1/README.md)
- **Status:** 2.1.1, 2026-11-26, the last 2.x version; version 3 is being built. 2,866 stars, 2,218 downloads. MIT. [crates.io](https://crates.io/crates/rustviz)

## 19. RustOwl

- **Shows:** on hover in the editor, coloured underlines: green for lifetime, blue for shared borrow, purple for mutable borrow, orange for moves and calls, red for errors. Runs on save. [claim] [README](https://github.com/cordx56/rustowl)
- **Data:** the compiler; pins nightly-2026-10-03. Speaks LSP with extra messages. [source] [toolchain file](https://raw.githubusercontent.com/cordx56/rustowl/main/rust-toolchain.toml), [claim] [README](https://github.com/cordx56/rustowl)
- **Status:** 1.0.0-rc.1, 2026-09-28. 5,290 stars, 11,253 downloads. MPL-2.0. [crates.io](https://crates.io/crates/rustowl)

## 20. Paralegal

- **Does:** checks privacy and security rules over a program dependence graph built from MIR. It is a checker, not a viewer. [claim] [README](https://github.com/brownsys/paralegal/blob/4f8e7587eef0a22e20fc669bc5a182d10c7e38fc/README.md)
- It can write its graph as DOT. [source] [pdg/src/dot.rs](https://github.com/brownsys/paralegal/blob/4f8e7587eef0a22e20fc669bc5a182d10c7e38fc/crates/pdg/src/dot.rs)
- **Status:** last commit 2026-12-11, pins nightly-2026-04-20. 55 stars. The crate on crates.io is only a placeholder. [repo](https://github.com/brownsys/paralegal)

## 21. ferrograph (found during the search)

- **Shows:** no picture. A query tool with a graph database: callers, dead code, what a change touches. [claim] [README](https://github.com/GarthDB/ferrograph/blob/ed81fcb89d561c16dd3b9baa39e03b4143c685b6/README.md)
- **Data:** tree-sitter plus names. Has `Owns`, `Borrows` and `BorrowsMut` links, but only from written types (`&mut T` in a field, parameter or return type), not from what the body does. [claim] [README](https://github.com/GarthDB/ferrograph/blob/ed81fcb89d561c16dd3b9baa39e03b4143c685b6/README.md)
- **Worth noting:** the only tool here that publishes measured accuracy. In a hand-checked sample, 75% of direct callers were right (21 of 28), and every wrong one came from a "low confidence" name match. [claim] [README](https://github.com/GarthDB/ferrograph/blob/ed81fcb89d561c16dd3b9baa39e03b4143c685b6/README.md)
- **Status:** 8.1.0, 2026-11-20. 6 stars, 527 downloads. MIT. [crates.io](https://crates.io/crates/ferrograph)

## 22. code-ranker (was code-split)

- **Shows:** file-level dependency graph, loops, size and complexity, in one HTML file that works offline. [claim] [README](https://github.com/ffedoroff/code-split/blob/348bb2bbcc9b3fcf3c1a7bfe755d38257b1091bc/README.md)
- **Data:** cargo plus `syn`. It once had a call graph made with rust-analyzer. The design document says function-level calls "would require rust-analyzer (slow, volatile), which has been removed". [claim] [DESIGN.md](https://github.com/ffedoroff/code-split/blob/348bb2bbcc9b3fcf3c1a7bfe755d38257b1091bc/docs/DESIGN.md)
- **Status:** last commit 2026-07-24. 15 stars. Apache-2.0. [repo](https://github.com/ffedoroff/code-split)

## Comparison

"Exact" means: names are resolved by a real type checker. It does not mean complete.

| Tool | Source of links | Exact? | Fields as items | Field read/write | Trait calls | Layout | Live updates |
|---|---|---|---|---|---|---|---|
| Strata (today) | rust-analyzer SCIP + `syn` | yes | yes | no | trait, then all impls | own, 2D zoom | full re-read |
| Crabviz | LSP call hierarchy | yes | hidden | no | plus impl lines | Graphviz | on demand |
| crabmap | `syn` + LSP + MIR | mixed, labelled | yes (named) | no | "possible" lines | force | full re-index |
| cargo-modules | `ra_ap_*` | yes, no bodies | as type links | no | no calls | Graphviz | no |
| cargo-arc | `syn` | `use` only | no | no | no calls | own, tree + arcs | full, on save |
| coviz | tree-sitter, first name wins | no | no | no | by name | Graphviz / canvas | no |
| code-graph-cli | tree-sitter, unique name only | no | no | no | by name | force, WebGL | per file |
| cargo-callgraph | `ra_ap_*` | yes | no | no | trait + each impl | Graphviz | stale cache |
| dep_graph_rs | `syn`, `use` lines | `use` only | no | no | no calls | Graphviz | no |
| rust_code_visualizer | `syn` | text match | yes | no | no calls | Graphviz | no |
| cargo-depgraph | cargo metadata | crates only | no | no | no calls | Graphviz | no |
| skelecode | tree-sitter + rules | partly | yes | no | by written type | terminal tree | not confirmed |
| rust-analyzer in editor | itself | yes | yes (named) | in one file at a time | concrete impl if known, else trait | lists | incremental |
| RustRover | own engine | yes [claim] | not confirmed | not confirmed | told apart [claim] | lists | incremental [claim] |
| Flowistry | compiler | yes | places in one function | yes | signatures | fades code | no |
| RustOwl | compiler | yes | per variable | borrow kind | n/a | underlines | on save |
| ferrograph | tree-sitter + names | no, measured | not checked | from types only | by name | none | full re-index |

---

# Part B. Where better data can come from

## B1. What the SCIP output has and lacks

All of this is from the rust-analyzer code of 2026-12-24. An older installed version may differ.

- **Roles.** Only `Definition` is ever set. Every other use has role 0. [source] [scip.rs, L189-L192](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/cli/scip.rs#L189-L192). The format itself has bits for `Import`, `WriteAccess`, `ReadAccess`, `Generated` and `Test`. [source] [scip.proto, L524](https://github.com/scip-code/scip/blob/a554fa9298e9406e7c3afba8aaf379c6418f7e60/scip.proto#L524)
- **Why.** The static index does not use the reference search that knows read and write. It walks every token and asks "what is this?". It stores only a range and "is this the definition". [source] [static_index.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/static_index.rs)
- **Implementations.** `relationships` is always empty, so "this type implements that trait" is not stated. [source] [scip.rs, L329](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/cli/scip.rs#L329). It can be read from symbol names of trait impl functions, which look like `impl#[MyStruct][MyTrait]func().` (seen in that file's tests).
- **Item extents are there.** Definitions carry `enclosing_range`: the whole item, with doc comments. [source] [scip.rs, L194](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/cli/scip.rs#L194)
- **Signatures are there** for the project's own items (`signature_documentation`). Not for the standard library or other crates outside the project folder: those are skipped. For a local variable the signature holds its worked-out type, like `let mut x: Vec<u8>`. [source] [scip.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/cli/scip.rs), [defs.rs, L330](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide-db/src/defs.rs#L330)
- **Tuple struct fields.** `self.0` resolves to a real field, so the use appears with the symbol `Type#0.`. A definition is written only if a token has exactly the definition's range, and for a tuple field that range is the type, not a name. [source] [navigation_target.rs, L569](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/navigation_target.rs#L569), [scip.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/cli/scip.rs). An existing SCIP file of a real project confirmed it: uses of `...StepId#0.` are present.
- **Plain tuple fields** (`pair.0`) get no symbol, by design. [source] [moniker.rs, L250](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/moniker.rs#L250)
- **One name, two targets.** `Point { x, y }` gives two entries at the same place: the local and the field. [source] [defs.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide-db/src/defs.rs), fixed in [issue 19393](https://github.com/rust-lang/rust-analyzer/issues/19393). A reader that keeps one link per position loses one of them.
- **Operators.** `a += b` on own types links to `add_assign`. It did not before: [issue 21127](https://github.com/rust-lang/rust-analyzer/issues/21127), reported 2025-11-25, now closed.
- **Trait calls are better than "always the trait".** If the type is known, the link goes straight to the implementation. Only `dyn Trait` and generic `T` stay at the trait. [source] [source_analyzer.rs, L1710](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/hir/src/source_analyzer.rs#L1710)
- **It always starts cold.** Each run loads the project, runs build scripts, starts the macro server and fills all caches. [source] [scip.rs, L51](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/cli/scip.rs#L51), [load-cargo](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/load-cargo/src/lib.rs)

### Known problems on GitHub (state on 2026-12-24)

| Issue | Problem | State |
|---|---|---|
| [23809](https://github.com/rust-lang/rust-analyzer/issues/23809) | No way to index only some files | open, 2026-12-10 |
| [23799](https://github.com/rust-lang/rust-analyzer/issues/23799) | Library, binaries, examples and tests of one package share symbol names. Two `main` functions get one symbol | open |
| [23710](https://github.com/rust-lang/rust-analyzer/issues/23710) | Cannot switch off build scripts and macros for `scip`; the config file is read but ignored for this | open |
| [23565](https://github.com/rust-lang/rust-analyzer/issues/23565) | A name made by `macro_rules!` has no SCIP link though the editor finds it | open |
| [18772](https://github.com/rust-lang/rust-analyzer/issues/18772) | Several `impl Type` blocks share one symbol; only the first is described | open |
| [18771](https://github.com/rust-lang/rust-analyzer/issues/18771) | Types and constants inside a function lack the function's name, so two can clash | open |
| [18140](https://github.com/rust-lang/rust-analyzer/issues/18140) | Indexing uses one thread. Reported: 19 min 49 s for a very large project | open |
| [2560](https://github.com/rust-lang/rust-analyzer/issues/2560) | References should say read or write | open since 2019 |
| [23604](https://github.com/rust-lang/rust-analyzer/issues/23604) | Files pulled in with `include!` were not indexed | reported 2026-11-03, now closed |

No issue was found that asks for read/write roles in SCIP itself, or for tuple field definitions.

The SCIP format is also moving: `range` and `enclosing_range` are now marked as old, in favour of typed ranges. [source] [scip.proto](https://github.com/scip-code/scip/blob/a554fa9298e9406e7c3afba8aaf379c6418f7e60/scip.proto)

## B2. How rust-analyzer decides read or write

- The categories are `WRITE`, `READ`, `IMPORT`, `TEST`. Only locals and fields get read or write. [source] [search.rs, L134](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide-db/src/search.rs#L134)
- The rule: go up from the name to the first binary expression. If it is an assignment and the name lies inside its left side, it is a write. Anything else is a read. The code says "This is not terribly accurate". [source] [search.rs, L1393](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide-db/src/search.rs#L1393)

What follows from that rule (read from code. Later tried on Komal: see "What we measured ourselves" in [the overview](00_overview_and_comparison.md)):

| Code | Answer | Really |
|---|---|---|
| `self.count = 1`, `self.count += 1` | write | write |
| `self.size.width = 1` | write for both | write |
| `self.items.push(x)` | **read** | changes it |
| `&mut self.items`, `self.items.iter_mut()` | **read** | may change it |
| `list[self.i] = 1` | **write** for `i` | read |
| `self.cell.borrow_mut()` | read | may change it |

- **In the editor (LSP):** `textDocument/references` throws the category away and returns places only. `textDocument/documentHighlight` keeps it, but for one file. [source] [request.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/handlers/request.rs), [to_proto.rs, L102](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/lsp/to_proto.rs#L102). It works on tuple struct fields. [source] [test at L899](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/highlight_related.rs#L899)
- **In-process:** `Analysis::find_all_refs` returns every file with its categories. [source] [references.rs, L48](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/references.rs#L48)

Two better signals for "may change it":

1. **Semantic tokens.** On a method call, the method's name gets the tags `mutable` and `reference` if it takes `&mut self`, and `consuming` if it takes `self` of a type that is not `Copy`. It works for library methods too. One request covers a whole file. Fields never get such a tag; it has to be read off the method after them. [source] [highlight.rs, L740](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/syntax_highlighting/highlight.rs#L740)
2. **Adjustments.** For any expression, rust-analyzer can say "the compiler adds `&mut` here". In-process: `Semantics::expr_adjustments`. Over LSP: the inlay hint `expressionAdjustmentHints`, off by default. [source] [semantics.rs, L1728](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/hir/src/semantics.rs#L1728), [adjustment.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/inlay_hints/adjustment.rs), [setting](https://rust-analyzer.github.io/book/configuration.html)

For closures, `captured_items` says whether each captured value is shared, mutable or moved. [source] [hir/lib.rs, L4333](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/hir/src/lib.rs#L4333)

Neither signal sees changes through `RefCell`, `Cell`, `Mutex` or atomics, because those take `&self`. A short list of names (`borrow_mut`, `lock`, `set`, `store`...) would be needed. [inference]

## B3. Four ways to use rust-analyzer

| | SCIP | LSIF | Language server (LSP) | `ra_ap_*` crates |
|---|---|---|---|---|
| Every name to its definition, in one go | yes | yes | no, one question per name | yes (`StaticIndex`, the same code SCIP uses) |
| After a save | from zero | from zero | reuses work | reuses work |
| Call hierarchy | build it from links | build it from links | yes | yes |
| Read/write | no | no | per file (weak rule) + semantic tokens | whole project (weak rule) + adjustments |
| Hover text | docs and signature | full hover | yes | yes |
| Types of expressions | locals' signatures only | hover on names | hover, inlay hints | `type_of_expr` |
| Who implements a trait | only from symbol names | no | yes | yes (`Impl::all_for_trait`) |
| Tuple struct fields | uses only | same index | yes | yes |
| Stability | file format, changing slowly | old format | **stable protocol** | **no promise** |
| Cost | one command | one command | write a small client; handle start-up and "not ready yet" | large build, regular breakage |

Sources: [lsif.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/rust-analyzer/src/cli/lsif.rs), [ide/lib.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/lib.rs), [hir/lib.rs, L3905](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/hir/src/lib.rs#L3905), [semantics.rs, L1772](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/hir/src/semantics.rs#L1772). LSIF keeps definitions, references and hover, but no read/write either.

### How updates work

- rust-analyzer stores results as linked questions and answers (the salsa library). Its main rule: "typing inside a function's body never invalidates global derived data". [claim] [architecture](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/docs/book/src/contributing/architecture.md)
- In code: keep one `AnalysisHost`, call `apply_change` after a save, take a new `analysis()`. [source] [ide/lib.rs, L181](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/lib.rs#L181)
- The standard library is marked as "rarely changes", so it is not checked again on each edit. That check used to cost about 300 ms. [claim] [post](https://rust-analyzer.github.io/blog/2023/07/24/durable-incrementality.html)
- `StaticIndex::compute` itself is a plain walk over all files. In a live process it would still walk every token, but the type answers below it would be reused. [inference from] [static_index.rs, L276](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/static_index.rs#L276). **How fast that is: not measured.**

### Cost of the `ra_ap_*` crates

- **No stability.** "The `ide` API of rust-analyzer are explicitly unstable, but the LSP interface is stable." [claim] [architecture](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/docs/book/src/contributing/architecture.md)
- **New version about every week:** 0.0.349 on 2026-08-24, 0.0.373 on 2026-12-21. [crates.io](https://crates.io/crates/ra_ap_ide/versions)
- **Needs a recent compiler:** Rust 1.98 for current versions. [crates.io](https://crates.io/crates/ra_ap_ide)
- **Exact pins.** All three tools here that use them pin one exact version. cargo-arc's is `=0.0.320`, cargo-callgraph's `=0.0.334`, cargo-modules' `=0.0.358`. None is current. cargo-modules has updated it dozens of times. [source] [changelog](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/CHANGELOG.md)
- **Size:** 33 `ra_ap_*` packages in each lock file, 280 packages in total for cargo-modules. [source] [Cargo.lock](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/Cargo.lock). Strata has six direct dependencies today.
- **Build time and program size:** no trustworthy numbers found.
- **Two projects gave up on rust-analyzer** for speed: cargo-arc (50 s to 0.5 s) and code-ranker ("slow, volatile"). Both needed only module links, which `syn` can do. [decision 013](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/adr/013-syn-as-primary-analysis-backend.md), [DESIGN.md](https://github.com/ffedoroff/code-split/blob/348bb2bbcc9b3fcf3c1a7bfe755d38257b1091bc/docs/DESIGN.md)
- **Who uses them:** 29 crates depend on `ra_ap_ide` and 46 on `ra_ap_hir`, counting rust-analyzer's own. Among them cargo-modules, cargo-arc (optional), cargo-callgraph, cargo-scan and evcxr. [list](https://crates.io/crates/ra_ap_ide/reverse_dependencies)

## B4. The compiler itself

**What it knows that rust-analyzer does not give**

- The exact function called after generics are filled in. `Instance::resolve` takes a function and its type arguments and returns the real target. [docs](https://doc.rust-lang.org/nightly/nightly-rustc/rustc_public/mir/mono/struct.Instance.html)
- `dyn Trait` calls stay open: they become a `Virtual` entry with a table index. [docs](https://doc.rust-lang.org/nightly/nightly-rustc/rustc_public/mir/mono/enum.InstanceKind.html). To list the likely targets you need extra analysis. RUPTA does it, needs nightly, and warns that large projects may need 128 GB of memory. [claim] [README](https://github.com/rustanlys/rupta)
- For every place in memory: changed or only read, borrowed or not (`MutatingUse`, `NonMutatingUse`). [docs](https://doc.rust-lang.org/nightly/nightly-rustc/rustc_middle/mir/visit/enum.PlaceContext.html)
- What flows into what (Flowistry, Paralegal).

**What it costs**

- Nightly, pinned to a date, with `rustc-dev`. Every such tool above pins one.
- The project must compile. A half-typed file gives nothing. [inference]
- MIR has lost much of the source shape. Flowistry says some expressions cannot be selected for this reason. [claim] [README](https://github.com/willcrichton/flowistry/blob/693ceda925bd1d39d8de413ce239cfa6a87bb665/README.md)
- **rustc_public** (once "Stable MIR") aims to fix the breakage. It is not on crates.io on 2026-12-24. Publishing is an accepted goal for 2026-2027. [goal](https://goals.rust-lang.org/2026/rustc-public.html)
- `-Z print-mono-items` and `-Z dump-mono-stats` list the concrete functions built, but not who calls whom. [docs](https://doc.rust-lang.org/nightly/unstable-book/compiler-flags/dump-mono-stats.html)
- cargo-call-stack makes a call graph from the compiler's low-level output. Support for function pointers and `dyn Trait` is "imperfect", and it was last tested on nightly 2023-11-13. [claim] [README](https://github.com/japaric/cargo-call-stack)

## B5. rustdoc JSON, tree-sitter, stack-graphs

- **rustdoc JSON.** Items, fields, variants, impls, signatures and spans, all resolved. No function bodies, so no calls and no field uses. Still experimental and nightly ([rustdoc book](https://doc.rust-lang.org/nightly/rustdoc/unstable-features.html)). Item kinds: [ItemEnum](https://docs.rs/rustdoc-types/latest/rustdoc_types/enum.ItemEnum.html). Things from macros have no span: [Item](https://docs.rs/rustdoc-types/latest/rustdoc_types/struct.Item.html). Good for one thing: a list of all traits a type has, including automatic ones. [inference]
- **tree-sitter.** Fast, survives broken code, many languages. Knows shapes, not meanings. The tools above show the price: coviz picks the first match, code-graph-cli drops anything unclear, ferrograph measured 75% on direct callers.
- **stack-graphs.** Name lookup rules on top of tree-sitter. The repository was archived on 2025-09-09. It has rules for Java, JavaScript, Python and TypeScript, none for Rust. [repo](https://github.com/github/stack-graphs)

## B6. Summary table

| Source of data | What it knows | Cost |
|---|---|---|
| `syn` | exact item and field positions; assignments and `&mut` as written | already used; no meaning of names; stops on a broken file |
| tree-sitter | same, on broken files too | no meaning of names |
| SCIP | every name to its target; item extents; signatures of own items | cold start on each run; no roles; no impl links |
| LSIF | about the same, plus hover | same; older format |
| rust-analyzer as a server | all of the editor's answers; semantic tokens per file; reuses work | a client to write; many small questions; memory stays in use |
| `ra_ap_*` in-process | everything rust-analyzer knows, whole project at once; reuses work | weekly breakage, large build, recent compiler |
| rustdoc JSON | all items and impls, resolved | nightly; no bodies |
| rustc_public / MIR | exact targets after generics; real changes and borrows | nightly pin; code must compile; far from source |
| Flowistry-style analysis | what affects what | same, and slow on large functions |
| pointer analysis (RUPTA) | likely targets of `dyn` calls | nightly; very heavy |

## B7. What this means for Strata [inference]

These steps go from small to large. Each works alone.

1. **Now, no new parts.** Use `syn` on each field use that SCIP reports. Left side of `=` or `+=` (but not inside `[...]`): write. Under `&mut`: may change. Inside `Type { x: ... }`: set at creation. Followed by a method: look at the method. For own methods, SCIP's signature says `&mut self`. For library methods SCIP says nothing, so mark as "unknown" or use a short list.
2. **Next, a running rust-analyzer over LSP.** Ask for semantic tokens of changed files. The `mutable` tag settles library methods such as `push`. The protocol is stable and the program is already there. A change in one file can change answers in another, so other open answers must be asked again too.
3. **Later, only if needed: `ra_ap_*`.** Same index as SCIP without the cold start, plus read/write for the whole project. Measure first: build time, memory, and time per save.

Keep three answers for a field use, not two: **reads**, **changes**, **may change**. Flowistry's `Definitely` / `Possibly` is the same idea.

---

# Ideas worth taking

| Idea | From |
|---|---|
| Show on each link where it came from and how sure it is | crabmap ([model.rs](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/src/model.rs)) |
| Draw "could go here" trait calls as dashed lines, not as normal ones | crabmap ([web/AGENTS.md](https://github.com/trtyr/crabmap/blob/bfd53e1c188c027ce95a1ecc196ffa6eea3f112a/web/AGENTS.md)) |
| Collapse a box and merge its links into one summary link | cargo-arc ([ARC_DIAGRAM.md](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/ARC_DIAGRAM.md)) |
| When a file does not parse, keep the last good map and name the file | cargo-arc (same) |
| Hover shows details in the side panel, click pins them | cargo-arc ([016](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/adr/016-sidebar-replaces-tooltip.md)) |
| Same code, same picture | cargo-arc ([001](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/adr/001-deterministic-tree-layout.md)) |
| Test links as their own kind, off by default | cargo-arc ([018](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/adr/018-edge-context-enum.md)) |
| Follow the file open in the editor | cargo-arc (README) |
| Say how far a thing is used: "only used by X", "widely used" | cargo-arc ([ARC_DIAGRAM.md](https://github.com/seflue/cargo-arc/blob/a94067c5b078f1041aea07704f8056be5b11cb4b/docs/ARC_DIAGRAM.md)) |
| Size times number of changes = where to look first | cargo-arc (README) |
| Colour by visibility | cargo-modules ([README](https://github.com/regexident/cargo-modules/blob/8c0252fb5a2eb7e6908ad92743a71a2673c38e87/README.md)) |
| Click a field, fade everything that does not touch it | Flowistry ([README](https://github.com/willcrichton/flowistry/blob/693ceda925bd1d39d8de413ce239cfa6a87bb665/README.md)) |
| One colour for shared borrow, one for mutable, one for move | RustOwl ([README](https://github.com/cordx56/rustowl)) |
| "Where is this built?" as its own list, apart from other uses | rust-analyzer ([references.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/references.rs)) |
| Size and offset of each field | rust-analyzer ([view_memory_layout.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/view_memory_layout.rs)) |
| Callbacks: treat a function's name passed as a value as its own kind of link. SCIP already reports the use; only the call is missing | rust-analyzer's incoming calls ([call_hierarchy.rs](https://github.com/rust-lang/rust-analyzer/blob/ccf1f4271bd2c72c4e70e963361b5c093e00cbbf/crates/ide/src/call_hierarchy.rs)) |
| Small filter language, `a->b` | dep_graph_rs ([query.rs](https://github.com/pseitz/dep_graph_rs/blob/5aaca2729316806b0d443a2291170a8d4c545d5b/src/query.rs)) |
| Check pictures against the compiler | RustViz ([README](https://github.com/rustviz/rustviz/blob/bb6a82c36f52ae85ffdddf5153ccae6f40d073e1/README.md)) |
| Measure accuracy on a hand-checked sample and publish it | ferrograph ([README](https://github.com/GarthDB/ferrograph/blob/ed81fcb89d561c16dd3b9baa39e03b4143c685b6/README.md)) |

# Mistakes to avoid

- **Linking by name only.** coviz sends every `new` to the first `new` it finds. code-graph-cli drops the unclear ones silently. Both look fine and are wrong.
- **Trusting rust-analyzer's read/write as it is.** `push` would show up as a read.
- **Showing guesses like facts.** A trait call to five implementations is five maybes.
- **A cache that does not notice edits.** cargo-callgraph checks only `Cargo.toml`.
- **Silent limits.** crabmap asks rust-analyzer about 200 functions by default. A larger project gets a mix of checked and unchecked links.
- **Graph soup.** Force layouts move on each run and slow down early; crabmap's notes name 200 nodes.
- **Tying a daily tool to one nightly.** The 2021 cargo-callgraph never moved on.
- **Putting `ra_ap_*` in without measuring.** Two projects took it out again.
- **Calling a module a test because of its name.** Crabviz looks for `tests`; `#[cfg(test)]` is the real mark.
- **One link per place in the text.** `Point { x }` is a local and a field at once.
- **One symbol, one definition.** Not true for packages with several binaries, or for types inside functions.
- **Running a project's build scripts on every save** when the code is not your own. `scip` cannot switch this off today.

# Not confirmed

- Time for an update after a save with a running rust-analyzer, or with `ra_ap_*`, on a project of 4,000 lines.
- Build time and program size with `ra_ap_*`.
- Whether RustRover draws diagrams of Rust types, or marks field reads and writes.
- How the installed rust-analyzer differs from the code read here (2026-12-24).
- Whether anyone asked for read/write roles or tuple field definitions in SCIP. The search found nothing, which is not proof.
- The table in B2 comes from reading the rule. Only assignments, `&mut` and methods like `push` were tried, on Komal.
