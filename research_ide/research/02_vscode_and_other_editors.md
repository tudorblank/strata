# VS Code set up for Rust, and every other editor

Looked up on 26 December 2026. RustRover is not in here, it has its own file.
**[data]** = a number we read ourselves from the source. **[maker]** = what the maker says. **[user]** = what a user wrote. None of the editors was run for this.

## The short version

1. **A real Rust setup is only 4 or 5 extensions:** rust-analyzer, a debugger (CodeLLDB), Error Lens, something for `Cargo.toml`, maybe a git helper. The rest is VS Code itself.
2. **VS Code is losing Rust people** (62 → 57 → 52 % in three years) **to Zed** (1 → 9 → 19 %) and Helix. Both are fast and work without setting up.
3. **What people miss most in young editors is boring:** debugger, search and replace, git, folding, reload when a file changed outside. That's the bar for Strata.
4. **Most wanted from rust-analyzer: tidy imports, and moving things between modules.** Open since 2020 and 2019. Exactly the refactoring wish for Strata, so it's a real gap, and hard.
5. **87 % read errors inside the editor**, and a third wait too long for them. Rust errors talk about several places at once, and a map can show those better than one line of red text.
6. **Editing outside the full file works:** Zed's multibuffer does it already.
7. **Extensions rot.** Todo Tree broke in May 2026, Error Lens was closed for changes on 22 December 2026, Even Better TOML had no update for two years.

---

## 1. What Rust people use

**[data]** From the yearly State of Rust survey, 2025 edition (17 November to 17 December 2025, 7,156 people, published [2 March 2026](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results)). The numbers are read from [its chart](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results/what-ide-do-you-use.png). People could pick several, so the columns add up to more than 100 %.

| Editor | 2023 | 2024 | 2025 |
|---|---|---|---|
| VS Code | 61.7 % | 56.7 % | **51.6 %** |
| Vim / Neovim | 31.0 % | 30.2 % | 29.4 % |
| Zed | 0.7 % | 8.9 % | **18.6 %** |
| RustRover | 16.4 % | 16.1 % | 14.4 % |
| Helix | 8.9 % | 10.3 % | **12.7 %** |
| Emacs and its relatives | 5.5 % | 5.7 % | 5.4 % |
| Other JetBrains editors with a Rust plugin | 10.6 % | 5.0 % | 3.4 % |
| Other | 3.6 % | 3.7 % | 3.6 % |
| Sublime Text | 2.3 % | 1.9 % | 1.7 % |
| A copy of VS Code built around AI | not asked | not asked | 1.2 % |
| Visual Studio | 0.7 % | 0.7 % | 0.8 % |

What it says: VS Code loses 5 points a year. The two that grow, Zed and Helix, are both written in Rust, fast, and work without setting anything up. Nearly everything except JetBrains stands on the same program underneath: rust-analyzer.

---

## 2. What people say hurts

**[data]** State of Rust 2025, "big problem / it gets in the way / no problem" for people's work ([report, PDF](https://raw.githubusercontent.com/rust-lang/surveys/main/surveys/2025/annual-survey/report/annual-survey-2025-report.pdf), 6,653 answers):

| | Big problem | Gets in the way |
|---|---|---|
| Slow compiling | 27 % | 55 % |
| Disk space (`target`) | 22 % | 50 % |
| Poor debugging | 20 % | 41 % |
| Splitting code across crates | 16 % | 44 % |
| Poor IDE support | **14 %** | **39 %** |
| Borrow checker refuses valid code | 9 % | 43 % |

So about half of the people say their editor support costs them time.

**[data]** Compiler speed survey 2025, over 3,700 people ([results, 10 September 2025](https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results)):

- **87 % look at errors as marks inside their editor**, first of all. A third of them call waiting for those marks a big blocker.
- More than **35 %** call "the editor and cargo block each other" a big problem. Both want the same `target` folder. The known way out is a second folder for the editor, which costs disk space.
- About 60 % still use cargo in a terminal. `cargo check` is what they run most after a change.
- 55 % wait more than ten seconds for a rebuild.

**[data]** Debugging survey 2026, over 2,300 people ([results, 7 September 2026](https://blog.rust-lang.org/2026/09/07/rust-debugging-survey-2026-results/)):

- Only **46 %** use a debugger with Rust today. 81 % say printing is easier or faster.
- What they do with one: 87 % step line by line, a bit over half get the stack of a crashed program.
- Of the tools, "lldb inside an editor" comes first after printing.
- What's wrong: **74 % "values are shown badly"**, 55 % "can't print variables", 51 % have trouble stepping (async and macros most).

---

## 3. The extensions

**[data]** Installs, version and last update asked from the VS Code marketplace on 26 December 2026 (its page is `marketplace.visualstudio.com/items?itemName=` plus the id). An "install" isn't a user of today. Extensions like GitLens are for all languages, so their numbers say nothing about Rust.

### The ones that carry a Rust setup

| Extension | Installs | Last update | What it solves | What's annoying |
|---|---|---|---|---|
| **rust-analyzer** `rust-lang.rust-analyzer` | 7.0 M | today, 4.8 stars | nearly everything that knows Rust: completion, errors, hints, go to, rename, run buttons | memory, waiting, blocks cargo. See below |
| **CodeLLDB** `vadimcn.vscode-lldb` | 11.3 M (C++ people too) | August 2026, 4.9 | debugging | enums and collections shown badly, [the most wanted fixes](https://github.com/vadimcn/codelldb/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc) are about that |
| **Error Lens** `usernamehw.errorlens` | 10.6 M | October 2026, 4.9 | writes the error at the end of the line, so you don't have to point at a thin red wave | **its repository was [closed for changes](https://github.com/usernamehw/vscode-error-lens) on 22 December 2026**. We found no reason given. Long Rust errors don't fit in one line |
| **Even Better TOML** `tamasfe.even-better-toml` | 5.2 M | **December 2024** | colors, checking and completion of keys in `Cargo.toml` | its list of allowed keys gets old: "[Cargo.toml schema update needed](https://github.com/tamasfe/taplo/issues/863)", April 2026, still open |
| **Dependi** `fill-labs.dependi` | 0.8 M | 23 December 2026, 4.4 | behind each dependency: is it the newest, does it have known security holes | parts cost money, a welcome tab [people wanted gone](https://github.com/filllabs/dependi/issues/175), asks the net |
| **crates** `serayuzgur.crates` | 1.9 M | given up, [became Dependi](https://github.com/serayuzgur/crates) | the same | dead, but still has twice the installs |

The forum answer to "[which extensions?](https://users.rust-lang.org/t/vs-code-extensions/98162)" (2023) is short: rust-analyzer and Even Better TOML are "all you need". CodeLLDB and Error Lens are the other two that come up. [user] The official VS Code page for Rust, [15 December 2026](https://code.visualstudio.com/docs/languages/rust), names only rust-analyzer and a debugger. So **a real Rust setup is 4 or 5 extensions, not 20.**

### General ones Rust people add

| Extension | Installs | Last update | What it solves | What's annoying |
|---|---|---|---|---|
| GitLens | 54.6 M | this week, **3.4** | who wrote this line, when and why; history of a line or a file | grew huge. Parts are paid or need an account ([its page](https://github.com/gitkraken/vscode-gitlens)) |
| Git Graph | 16.0 M | **April 2021**, 4.9 | a picture of the branches | five years without an update and still loved: it does one thing |
| Todo Tree | 8.0 M | **April 2023** | a list of all TODO and FIXME | **[broke in May 2026](https://github.com/Gruntfuggly/todo-tree/issues/925)** when VS Code moved a file it relied on. Nobody fixes it, others [made a copy](https://github.com/Gruntfuggly/todo-tree/issues/935) |
| Bookmarks | 5.3 M | November 2026, 4.6 | mark lines and jump between them | nothing big found |
| Test Explorer UI | 5.7 M | 2024 | list of tests with ticks | not needed any more, VS Code has its own |
| Code Spell Checker | 18.8 M | this month, 4.5 | typos in names and comments | not looked at |
| Better Comments | 10.9 M | November 2026, 4.8 | colors for `!`, `?`, `TODO` in comments | taste |
| Coverage Gutters | 1.0 M | September 2026, 4.9 | green and red at the line numbers: did a test run this? | you make the coverage file yourself first |
| Vim / Neovim keys | 9.3 M / 0.7 M | alive | Vim's keys inside VS Code | never exactly like the real one |

### Small Rust ones

| Extension | Installs | State | The idea |
|---|---|---|---|
| Rust Syntax | 1.6 M | 2022 | better colors. Not needed with rust-analyzer's own coloring |
| Rust Doc Viewer | 0.33 M | 2023 | `cargo doc` pages inside the editor |
| panicbit Cargo | 0.22 M | 2024 | cargo commands from the menu |
| Rust Test Explorer | 0.19 M | **2019** | replaced by rust-analyzer's own (a setting, **off by default**, [asked for from 2020 to 2024](https://github.com/rust-lang/rust-analyzer/issues/3601)) |
| **Rust Mod Generator** | 0.18 M | July 2025 | makes a module: the file **and** the `mod` line. People install something only for that |
| Rust Targets | 0.17 M | January 2025 | switch between Windows, Linux and so on |
| Rust Flash Snippets, Trusty Rusty Snippets | 0.18 M, 0.01 M | 2024, 2018 | ready pieces of code. Nearly nobody bothers |
| RustOwl | 0.010 M (but [5,291 stars](https://github.com/cordx56/rustowl)) | May 2026 | draws lifetimes under a variable. Known from file 03 |

**New in 2026, tiny, but look at what they do:** all of them try to close the same holes.

| Extension | Installs | What it does [maker] |
|---|---|---|
| Cargo Runner | 3,157 | "Run Rust without waiting for rust-analyzer" |
| Rust Dev Toolkit | 760 | a list of cargo tasks, crates.io helper |
| **Rust AutoMod** | 470 | keeps `mod.rs`, `lib.rs`, `main.rs` right by itself |
| Fancy Crates | 120 | outdated dependencies, also from your own package server |
| **Nifty Tools for Rust** | 18 | sorts and merges `use` lines, **moves things into module files**, splits a file |

"Move this somewhere else and fix all the `mod` and `use` lines" isn't solved in VS Code. That matches rust-analyzer's own wish list: of all questions there, "[organize imports](https://github.com/rust-lang/rust-analyzer/issues/5131)" (236 thumbs) is first and "[Move item](https://github.com/rust-lang/rust-analyzer/issues/2178)" (104 thumbs, **open since 2019**) is fifth.

### What rust-analyzer's VS Code part adds by itself

Read from [its list of commands and settings](https://github.com/rust-lang/rust-analyzer/blob/master/editors/code/package.json) (220 settings) and [the list of things it does outside the normal protocol](https://rust-analyzer.github.io/book/contributing/lsp-extensions.html). **Every other editor has to rebuild these by hand. Strata too:**

- Run and Debug buttons over `main` and each test (runnables). "Peek related tests".
- Expand this macro, step by step or all.
- Go to the parent module, to the child modules, to `Cargo.toml`, to the docs page of a thing.
- Join lines, matching brace, move item up or down, Enter that continues a comment, `=` that adds the `;`.
- Search and replace by structure: `foo($a, $b) ==>> $a.foo($b)`.
- The compiler's full message in its own colors. How a type lies in memory. The list of dependencies.
- "Update test" for tests that compare with a stored text.

### What's wrong with rust-analyzer, by votes

[Issues sorted by thumbs up](https://github.com/rust-lang/rust-analyzer/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc), 26 December 2026 [data]:

| Thumbs | Wish | State |
|---|---|---|
| 236 | organize imports | open since 2020 |
| 167 | [keep its knowledge on disk](https://github.com/rust-lang/rust-analyzer/issues/4712) instead of starting from nothing each time | open since 2020 |
| 104 | move item | open since 2019 |
| 100 | [`rust-analyzer.toml`](https://github.com/rust-lang/rust-analyzer/issues/13529), settings that go with the project | open since 2022 |
| 97 | [make it faster](https://github.com/rust-lang/rust-analyzer/issues/17491) | open |
| 75 | [errors while typing](https://github.com/rust-lang/rust-analyzer/issues/3107), not only after saving | open since 2020 |
| 69 + 57 | too much memory and processor | closed |
| 37 | "[failed to discover workspace](https://github.com/rust-lang/rust-analyzer/issues/13226)" could be more helpful | open |

[user] From [Hacker News, 21 August 2026](https://news.ycombinator.com/item?id=49393052): "taking 2GiB of RAM per instance definitely hurts", another one "regularly goes over 8gb", a third 9.4 GB. In the same place a rust-analyzer developer says big savings are coming.

**The surprise of that week: [Rust Glancer](https://rust-glancer.github.io/blog/hello-world/)**, a second Rust server next to rust-analyzer. It keeps its knowledge on disk, stays under about 100 MB when idle, and doesn't have to read everything again after a restart. [Version 0.5](https://rust-glancer.github.io/blog/0-5-0/) (24 November) says it's as fast as rust-analyzer in most cases, [0.6](https://rust-glancer.github.io/blog/0-6-0/) (24 December) handles proc macros by describing them instead of running them. All [maker], one person, five months old. The man who started rust-analyzer calls it "[incredibly cool](https://matklad.github.io/2026/08/21/rust-glancer.html)". Strata keeps 2.8 GB busy with rust-analyzer, so this is worth watching, not worth switching to yet.

---

## 4. The boring things nobody thinks about until they're gone

### What people really press

**[data]** The best numbers we found: professional C# developers in Visual Studio, over 6,300 hours, 27 to 84 people ([Amann and others, 2016](https://snadi.github.io/assets/pdf/pubs/AmannSANER16.pdf)). Old and not Rust, but the authors say the top ten look very much like an older study of Eclipse.

- Commands: completion 20 %, step in the debugger 13 %, **paste 8 %**, start debugger 7 %, **copy 5 %**, **save 5 %**, next window 2 %, quick fix 2 %.
- Tools, uses per day: completion 79, build 13, debugger 13, **text search 7.7, quick fix 7.7, code search 7.1, version control 6.4**, comment and uncomment 2.3, tests 1.9.
- The three quick fixes used most: **clean up imports**, fix a name, shorten a type.
- 22 % of the time inside the editor goes to finding the way, 29 % to writing and running.

So the everyday things are typing, completion, paste, save, search, quick fix, version control. Most of the rest is used once a day or less.

**Speed of typing:** in a study with 31 people ([2023](https://epub.uni-regensburg.de/55007/1/text-input-latency.pdf)), 200 ms instead of 20 ms didn't slow down copying a text, but it clearly slowed down *correcting* one. Fast typers notice it more. Changing code is correcting.

### What people miss in young editors

This is the nearest thing to proof for "they'd leave without it": three editors that started small, and what their users voted for. Thumbs up on GitHub, 26 December 2026 [data]. It misses people who left without writing anything, and it counts loud wishes more than quiet ones. Many of these are built by now; the number says how much people wanted it. "–" = not among the most wanted, or there from the start.

| Missing | [Zed](https://github.com/zed-industries/zed/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc) | [Helix](https://github.com/helix-editor/helix/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc) | [Lapce](https://github.com/lapce/lapce/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc) |
|---|---|---|---|
| Debugger | **2137**, the first of all | 114 | 12 |
| Runs on my system | Linux 1336, Windows 723 | – | Linux 24 |
| Test runner | 905, still open | – | – |
| Good search box | 889 | 73 | search and replace 41 |
| Compare two files | 794 | **260**, open | – |
| Sticky scroll | 733 | 78 | – |
| My keys (Vim, Helix ...) | 692 | – | 136 + 47 |
| Git: see, stage, commit | 565 + 398 + 354 + 207 | 122 + blame 104 | 13 |
| Folding | – | **492**, the first of all | 29 |
| **File changed outside: reload** | [178](https://github.com/zed-industries/zed/issues/38109) | **[359](https://github.com/helix-editor/helix/issues/1125), open since 2021** | – |
| Remember my session | – | 266 | – |
| Terminal inside | – | 249 | – |
| Error text in the line | 381 | – | – |
| Semantic colors | 382 | – | – |
| Font sharp on normal screens | 514 | – | 14 |
| File tree | – | 156 | – |
| Soft wrap | – | 109 | 85 |
| Undo a deleted file | [172](https://github.com/zed-industries/zed/issues/5039) | – | – |
| Find the file's own indentation | 140, open | – | – |
| Other encodings than UTF-8 | 295 | – | – |
| Minimap | 345 | – | – |
| Rainbow brackets, smooth scrolling | 1122, 934 | – | 25 |
| Merge conflicts | – | 82 | – |

And in VS Code's own history ([closed, by votes](https://github.com/microsoft/vscode/issues?q=is%3Aissue+is%3Aclosed+sort%3Areactions-%2B1-desc)): floating windows 2876, git status in the file list 2285, three-way merge 1462, symbol tree 1062, minimap 1057, grid of editors 1000, local history 429, **keep unsaved files when closing 367**.

### The checklist, by how fast somebody leaves

The order is our judgement, from the numbers above. The last column says what's special on a map.

**A. Within a minute.** One of these wrong and nobody writes a second line.

| Thing | On a map |
|---|---|
| Typing with no delay, sharp letters, on normal screens too | draws the whole map each frame: never wait for the map or rust-analyzer |
| Undo and redo that never lose anything, grouped by word, not by letter | one history for text and map is the wish. **Ctrl+Z in a text field must undo the text**, not move the camera |
| Selecting: double click = word, triple = line, Shift+click, Shift+arrows, Ctrl+arrows, Home, End | clicks already mean "select a box" and "jump". Inside open code they must mean text |
| Copy, cut, paste. With nothing selected: the whole line. Paste with right indentation | – |
| Save, and a clear sign for "not saved" | show it on the box, so it's seen from far away |
| Never losing work: unsaved text survives a crash | write it beside the project's own memory, not into the `.rs` |
| Enter keeps the indentation, Tab indents a selection, brackets close by themselves | – |
| Find in this file (Ctrl+F), all hits marked | mark hits on the map too. Already there |
| Accents, dead keys, Asian input | winit gives it. The little window has to stand at the cursor, at any zoom. Zed had [bug after bug](https://github.com/zed-industries/zed/issues?q=is%3Aissue+IME+in%3Atitle) here |

**B. Within an hour.**

| Thing | On a map |
|---|---|
| Completion, errors in the line, hover, go to definition, all uses, rename, quick fix (Ctrl+.) | from rust-analyzer |
| Format on save (rustfmt), with an off switch | the code moves: keep the cursor and the picture still. [Some hate it](https://news.ycombinator.com/item?id=47951845), and it's Zed's default |
| Open file by a few letters (Ctrl+P), go to symbol, search everywhere (Ctrl+Shift+F) | fly there |
| **Back and forward** to where I was | camera and cursor together |
| Replace in all files, with regex and a look first | show the changed boxes lit up |
| Comment lines (Ctrl+/), move and copy a line, delete a line | – |
| Several cursors (Ctrl+D, Alt+click), column selection | across boxes? Not at first |
| Files changed outside: reload by themselves. Changed on both sides: ask | Strata follows saves already. Now it can also *lose* text |
| Terminal, or at least "run this and show the output" | 60 % use cargo in a terminal |
| Two pieces of code next to each other | the map does it, if things can be pinned |

**C. Within a day.**

| Thing | On a map |
|---|---|
| Git: what changed (at the line), stage, commit, take one change back, blame | the map colors changes already |
| Compare: old next to new | there, reading only |
| Merge conflicts. At least colors and "mine / theirs / both" | without it people open another editor in the worst moment |
| Folding, sticky header (which function am I in?), breadcrumbs | **zoom replaces folding and breadcrumbs.** The sticky header is still needed in long functions |
| Debugger: stop here, step, look at values | 46 % use one with Rust |
| Test list, run one, run the failed again | color the boxes |
| Change keys, theme, font size. Settings in a text file | Vim keys: 29 % of Rust people use Vim or Neovim |
| Files that aren't `.rs`: `Cargo.toml`, `README.md`, `.sql`, `.html` | a map of Rust only shows Rust. This is easy to forget |
| New file, rename, move, delete, **with undo** | modules included |

**D. Within a week, or only for some.**

| Thing | Note |
|---|---|
| Screen readers, keyboard for everything, high contrast, big text | VS Code [has all of it](https://code.visualstudio.com/docs/configure/accessibility/accessibility). Zed closed "[VoiceOver support](https://github.com/zed-industries/zed/issues/7895)" as not planned in December 2025, and at 1.0 [people were still asking](https://news.ycombinator.com/item?id=47949486). Few votes, because those people can't use it at all |
| Working on another machine (SSH, containers) | 650 + 771 thumbs in Zed. Hard |
| Very big files, very long lines | don't freeze. Generated Rust gets long |
| Line ends (Windows), other encodings, `.editorconfig` | **keep what the file has.** A diff where every line changed is unforgivable |
| Spell check, tasks, snippets | rust-analyzer's completions replace most snippets |
| Autosave, local history | nice with a shared history |
| Minimap | the map is one |
| Record a macro | 1,229 votes in VS Code, open for ten years. People live without |

---

## 5. The other editors: what each does better

State from their repositories, 26 December 2026 [data]. What's good about them is mostly [maker] or [user].

### Zed (18.6 %)

[Repository](https://github.com/zed-industries/zed), version 1.33 from 16 December 2026, one release a week. Written in Rust, draws on the graphics card, like Strata.

- **Everything Rust is there from the start**: rust-analyzer, CodeLLDB, run buttons, tests as tasks ([docs](https://zed.dev/docs/languages/rust.md)). No shopping for extensions.
- **Multibuffer.** [The best idea here for Strata](https://zed.dev/docs/multibuffers.md): all uses, all errors or all search hits in one page, as small windows into the real files. **You type in them, and it changes the real files.** That's "edit from any view", already in use by many people.
- **The debugger sets itself up** from cargo, and writes values into the code ([June 2025](https://zed.dev/blog/debugger)). At that time no watch list and no memory view.
- **One click selects, a double click goes there**, in its [list of symbols](https://zed.dev/docs/outline-panel.md). In the [file list](https://zed.dev/docs/project-panel.md) one click shows a preview, a double click keeps it open.
- Weak: files changed outside ([178 thumbs](https://github.com/zed-industries/zed/issues/38109), many repairs), no [call hierarchy panel](https://github.com/zed-industries/zed/issues/14203) (Strata has that), blurry letters on normal screens for years, and [refactorings](https://news.ycombinator.com/item?id=47951605): one JetBrains user liked the speed, "badly" missed those, and went back.
- One user's reason to stay with VS Code: Zed didn't [underline the variables that are `mut`](https://news.ycombinator.com/item?id=47951845), "the killer feature of Rust in VS Code". A tiny thing, and it tells you something about the code. (Zed got [semantic colors](https://github.com/zed-industries/zed/issues/7450) in February 2026. We didn't check whether that brings the underline.)

**How much work it was:** Zed's makers [say](https://zed.dev/blog/zed-1-0) five years and over a million lines to 1.0, with a paid team. The debugger was asked for in December 2022 and came in June 2025.

### Vim and Neovim (29.4 %)

[Neovim](https://github.com/neovim/neovim) 0.13 is from 9 December 2026. For Rust there's [rustaceanvim](https://github.com/mrcjkb/rustaceanvim), 9.2.4 from 13 December, 3,199 stars, 21 open issues. It works without configuration and rebuilds rust-analyzer's extras (section 3). Better than VS Code:

- **`renderDiagnostic`: the whole compiler message, as `cargo build` prints it**, with all arrows. Their words: "useful for solving bugs around borrowing and generics, as it consolidates the important bits (sometimes across files) together."
- **`relatedDiagnostics`**: jump between the places that belong to one error.
- `explainError`: the long explanation of `E0502` and so on.
- "Again" for the last run, test or debug. One key.
- Failed tests become marks in the code.
- It can use [lspmux](https://codeberg.org/p2502/lspmux): **several editors share one rust-analyzer**, instead of paying the memory twice. Interesting while people run Strata next to their own editor.
- Weak: "using neovim with plugins feels like using a rolling Linux distro, [you never know what breaks next](https://news.ycombinator.com/item?id=47285860)" [user].

### Helix (12.7 %)

[Repository](https://github.com/helix-editor/helix), last release July 2025, work goes on (last change 30 November 2026). In a terminal.

- **First select, then act.** You see what will change before it does. That's exactly the "first click selects, second click jumps" wish, as the idea behind a whole editor.
- **Select by meaning**: the function, the argument, the next bigger piece ([textobjects](https://docs.helix-editor.com/textobjects.html)). Strata's boxes are already such pieces.
- Works with nearly no settings: "[my config is still under 50 lines](https://news.ycombinator.com/item?id=47285991)" [user].
- Weak: no folding, no reload when a file changes outside (both asked for since 2021 or 2022), no plugins. One fan [opens VS Code](https://news.ycombinator.com/item?id=47288628) "every time I need search-and-replace or an easy git-blame". That's what happens with a missing basic: the person doesn't leave, they open a second editor, and then a bit more often.

### Emacs (5.4 %)

[rustic](https://github.com/emacs-rustic/rustic), work goes on in a new place (184 stars, last change September 2026; [the old one](https://github.com/brotzeit/rustic) has stood still since August 2024).

- Compiler output is a page where each error is a link. A menu for cargo. **"Add the missing dependencies to `Cargo.toml`"** as one command.
- **Magit**, its git program, is so good that people who left Emacs [still open it for that](https://news.ycombinator.com/item?id=46499363) [user].
- Weak: it stands still while it waits: "[painful blocking pauses](https://news.ycombinator.com/item?id=46506712)" with rust-analyzer [user]. Never let the drawing wait for rust-analyzer.

### The small ones

| Editor | State | Worth knowing |
|---|---|---|
| **Lapce** | [0.4.6](https://github.com/lapce/lapce), January 2026, 39,286 stars, 918 open issues | Also Rust and also graphics card. Isn't even on the survey's chart. Search and replace, line wrap and automatic saving came late. **Many stars, few users.** The best warning for Strata |
| **Sublime Text** (1.7 %) | [Rust Enhanced](https://github.com/rust-lang/rust-enhanced) July 2026, [LSP-rust-analyzer](https://github.com/sublimelsp/LSP-rust-analyzer) December 2026 | People keep it [for huge files](https://news.ycombinator.com/item?id=46499541) |
| **Visual Studio** (0.8 %) | [rust-analyzer.vs](https://marketplace.visualstudio.com/items?itemName=kitamstudios.RustAnalyzer), 44,926 installs, last release June 2025 | From one small maker. Its page says 2022, we found nothing about Visual Studio 2026 |
| **Kate** | alive | [Its language server plugin](https://docs.kde.org/stable_kf6/en/kate/kate/kate-application-plugin-lspclient.html) has go to, rename, quick fix and format on save. Too few users for the chart |

---

## 6. What Strata should take from this

"How hard" is our guess, for the code as it is now (about 14,000 lines, own drawing, winit, rust-analyzer already running).

**The most honest finding first.** Nobody we read left an editor for lack of a map. They leave or come back because of search and replace, git, debugger, reload, sharp letters. Zed needed five years for all that. So: **don't try to replace VS Code on the first day. Let people edit in Strata, and keep the key E (open in my editor) as good as it is now.** Then each basic that's added means one trip less to the other editor.

### Must have, before anyone edits for real

| | What | Why | How hard |
|---|---|---|---|
| 1 | **A text field that's really good**: everything in list A | half a text field is worse than none | **hard**, and boring. The biggest piece of all. Input of finished Asian text arrives already (`window.rs`), the half-written part isn't shown as far as we saw |
| 2 | **Never lose or overwrite text**: unsaved text survives a crash; a file changed outside reloads by itself, and asks when both changed; line ends and encoding stay as they are | Helix 359, Zed 178, VS Code 367 thumbs | medium |
| 3 | **Undo that's always right.** In text, Ctrl+Z means text | the wish is one history for text and map. See traps | medium |
| 4 | **Completion, errors in the line, hover, quick fix, rename, format on save** | completion is the most used tool there is; 87 % read errors in the editor | medium to hard. rust-analyzer has the answers, showing them well is the work |
| 5 | **The compiler's whole message**, with a jump to each place it names, lines drawn on the map between them | borrow errors talk about 2 or 3 places at once. Error Lens squeezes them into one line. A map can show all. Also the base for the borrow helper | medium. The best mix of "needed" and "only Strata can" |
| 6 | **Own `target` folder for checking**, or at least say when cargo is waiting | 35 % call the blocking a big problem | easy. Costs disk space: say so, 22 % suffer from that too |
| 7 | **Search and replace everywhere**, with a look first, hits lit up on the map | reason number one to open the other editor | medium, search is there |
| 8 | **First click selects, second goes in** | Zed's symbol list and Helix do it that way | easy |

### Great, and Strata could be better than the others

| | What | Why | How hard |
|---|---|---|---|
| 9 | **All uses on one page, and you can type there** (Zed's multibuffer). In Strata: "keep these six functions next to each other", editable | the best proof that editing outside the full file works | medium, after 1 |
| 10 | **Organize `use`, move an item to another module, `mod` lines by themselves** | rust-analyzer's most wanted (236) and fifth (104, since 2019). Five small extensions try it | **hard** to get right. rust-analyzer won't do it for you today. The refactoring research should decide |
| 11 | **Run, test and "again"** at each function. Boxes turn green or red. Tests that belong to this function | rust-analyzer gives runnables and related tests. Zed's test runner is still an open wish with 905 | easy to medium |
| 12 | **Git: the changed lines, stage, commit, take one change back, blame** | used 6 times a day; people open VS Code only for this | medium. Showing is there, doing isn't |
| 13 | **Underline `mut`**, and what gets changed through `&mut` | small, true, and people stay for it | easy: rust-analyzer says it |
| 14 | **`Cargo.toml` as a real place**: newest version? feature names, "add this crate" | Dependi and Even Better TOML are on every list | medium. Asking crates.io means going online: only when told to |
| 15 | **Output of cargo with links** back to the code | 60 % run cargo in a terminal | easy, and nine tenths of what a terminal is for |
| 16 | **Vim keys** | 29 % use Vim or Neovim | medium to hard, and half of it annoys more than none |

### Later

- **Debugger.** The most wanted thing in Zed, but only 46 % use one with Rust, and the main trouble (values shown badly) comes from below the editor. A map that shows where the program stopped, with the chain of calls, would be new and good. Hard. Until then: E.
- **A full terminal.** A project of its own. Number 15 first.
- **Merge conflicts**, coverage colors (read an existing file), TODO list (plain search, one line in the overview), bookmarks (notes do it).
- **Accessibility.** Hard with own drawing, and hard to add at the end. At least from the start: everything by keyboard, big text, strong contrast, never color alone.

### Skip

| What | Why |
|---|---|
| Minimap, breadcrumbs, code folding as in VS Code | zoom does all three |
| Rainbow brackets, moving cursors, icon sets, colored comments | many votes, but nobody understands Rust better with them. If somebody asks: a setting, off |
| Snippets of our own | 0.18 M installs against rust-analyzer's 7 M |
| Extensions, a market | Todo Tree broke by itself, Error Lens got closed. For a small tool: build the five good ones in |
| 220 settings | rust-analyzer has them, and few people will ever see them. A handful, and `.editorconfig`, `rustfmt.toml` respected |
| Working on another machine, other languages | too big for now. But open and save every text file |

---

## 7. Traps

1. **"Just a text editor."** The text field is most of the work and none of the fun. Lapce has 39,286 stars, and isn't on the survey's chart.
2. **One undo for everything** can go wrong: you type, move a box, press Ctrl+Z, and something far away changes, unseen. Rule: undo what's in front of you; what's outside the view flies into view first. A rename over 20 files is **one** step.
3. **Clicking means two things.** "Select a box" and "put the cursor here" need one clear border: open code is text, closed boxes are boxes.
4. **Text that's too small to read shouldn't be typed into.** Typing zooms in, or is off.
5. **Formatting moves everything.** Format on save makes functions longer, boxes grow, the map pushes. The line with the cursor must stay where it is on the screen.
6. **Waiting.** Never let a key wait for rust-analyzer. A third already calls waiting for error marks a big blocker. Show old marks paler instead of none.
7. **Old error marks.** The compiler only checks saved files, so while you type its marks belong to an older text. Move them with the text, and take them away when the place is gone. Marks that stay after the fix were one of the most voted bugs in [Error Lens](https://github.com/usernamehw/vscode-error-lens/issues/121).
8. **Memory twice.** Strata and VS Code open on one project are two rust-analyzers. People complain about one.
9. **Voting isn't need.** The new VS Code icon got 1,803 thumbs, screen readers in Zed 14.
10. **Saving a file is a promise.** Until now Strata could at worst show something wrong. From now on it can destroy work. That's the real border between a map and an editor.

## What we couldn't find out

- How many Rust people have which extension. The marketplace only counts installs, and not by language. We think the number includes everybody who ever installed it, but didn't find that written down.
- Why Error Lens was closed for changes, and whether somebody goes on with it.
- Which missing thing really makes people leave. No study found. Section 4 comes from votes, comments and one old study of C# developers.
- r/rust wasn't read. The voices here are from Hacker News, GitHub and the Rust forum, a handful each: examples, not a measurement.
- How fast typing really is in Zed, VS Code and others: the numbers we saw contradict each other, so none is given.
- Whether Zed works with screen readers today.
- The newest survey is from the end of 2025. Zed 1.0 came after it, so today's shares may be different.
