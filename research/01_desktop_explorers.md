# Desktop and IDE tools for exploring a codebase

Checked on 2026-12-24.

How to read this:

- **[source]** = read in the tool's own source code or raw docs. Strongest.
- **[docs]** = read on the maker's page.
- **[excerpt]** = only seen as a search-engine excerpt of the maker's page, because the page refused to be read directly. Weaker. All SciTools pages are in this group.
- **[claim]** = the maker says it about itself. Not tested.
- **[opinion]** = a user said it.
- "Not confirmed" = looked for it, could not prove it.
- Nothing was installed or run. So nothing here is about how a tool feels in the hand, except where users say it.

## The short version

1. **Sourcetrail never separated reading a field from writing it.** Users asked for it in 2016 and the request was still open when the project closed. Most of the older paid tools do separate it.
2. **Nobody in this list does members, read/write AND a zoomable map with real code inside, together.** At least not that could be confirmed.
3. **rust-analyzer knows read from write, but does not put it in the SCIP file.** SCIP has a place for it. The exporter leaves it empty. So Strata has to work it out itself.
4. **Sourcetrail tried one big graph of everything first and dropped it.** It then showed one symbol and its direct neighbours only. (Second-hand source.)
5. Two commercial tools added Rust in 2026: Understand (version 8.0) and CppDepend (beta).

---

## 1. Sourcetrail

The closest ancestor. Desktop app. Three parts on one screen: search on top, graph on the left, code on the right. Click a thing in any of them and all of them follow.

### What it shows

- Levels: file, namespace/package, class/struct, type, typedef, enum and enum constant, field/variable, function/method, macro. [source] ([NodeKind.h](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/data/NodeKind.h))
- There is **no zoom from folders down to code**. Zoom only makes the picture bigger. You move by clicking a symbol; it becomes the active one and the graph is rebuilt around it. [source] ([docs, Graph View](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#graph-view))
- Folders are not a node kind. You can group nodes by namespace/package or by file. [source] ([docs, Node Grouping](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#node-grouping))
- The start screen is an overview: all symbols by kind in the graph, statistics in the code side. [source] ([docs](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md))
- Code side has two modes. **Snippet list**: every place the active symbol is used, all at once, grouped by file, definition on top. **Single file**: one whole file. A line above each snippet names the function or class around it; click it to see the whole scope. [source] ([docs, Code View](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#code-view))
- Hatched (striped) nodes = used in your code but defined outside it. [source] ([docs, Hatching](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#graph-visualization))

### Members

- A class is a box with its members nested inside, split by **access**: public, protected, private. [source] ([docs, Nodes](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#nodes))
- Fields and functions are **mixed inside the same access group**. Only colour tells them apart: blue = variables and fields, yellow = functions, gray = types. [source] ([docs, Colors](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md), [GraphController.cpp, createDummyNodeTopDown](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/component/controller/GraphController.cpp))
- Edges use the same colours as what they point at: blue edge = variable access, yellow = call, gray = type use. Easy to learn. [source] ([docs, Colors](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md))
- By default only members that have a visible edge are shown. A number on the expand arrow says how many are hidden. The active class opens by itself. [source] ([docs, Nodes](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#nodes), [autoExpandActiveNode](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/component/controller/GraphController.cpp))
- Clicking a field makes it active: every function that touches it appears as a node with a blue edge, and every line appears on the code side.
- **No read/write split.** There is one single kind, `EDGE_USAGE`. The recording step has one kind too, `REFERENCE_USAGE`. [source] ([Edge.h](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/data/graph/Edge.h), [ReferenceKind.h](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/data/parser/ReferenceKind.h))
- Users wanted it: "Filter by read/write access to fields/variables", opened February 2016, still open. One user asked for **styling the edges where assignments happen** and pointed at Eclipse, which shows R, W and RW. [source] ([issue 33](https://github.com/CoatiSoftware/Sourcetrail/issues/33))
- The living fork has the same edge list, so still no split. [source] ([fork's Edge.h](https://github.com/petermost/Sourcetrail/blob/master/src/lib/data/graph/Edge.h))
- A 2025 request in the fork: sort the members inside a box, because finding one is slow. [source] ([fork issue 56](https://github.com/petermost/Sourcetrail/issues/56))

### Best interactions

- **Custom trail.** Pick a start symbol, then one of three: all paths to a target symbol, everything it uses, everything that uses it. Set max depth, direction, and which node and edge kinds count. Even "member of" can count as a step. [source] ([docs, Custom Trail](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#custom-trail-dialog))
- One-click trails for the usual ones: call graph, inheritance chain, include tree, with a depth slider. [source] ([same](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#custom-trail))
- **Click an edge** to see the exact lines that cause it. [source] ([docs, Edges](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#edges))
- **Fuzzy search**: skip letters. Each result shows its kind and colour. Start with `?` for full-text, `??` for case-sensitive. [source] ([docs, Search Bar](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#search-bar))
- Back, forward, and a list of recently active symbols. Tabs. [source] ([docs](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#back--forward))
- Bookmarks for nodes **and edges**, with a comment and a category. [source] ([docs](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md))
- Hover shows the full signature, and the **types inside the signature are clickable**. It also shows the reference count. [source] ([docs, Tooltips](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#tooltips))
- Next/previous reference with a key. Next/previous use of a local variable too. [source] ([docs, Shortcuts](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#shortcuts))
- Editor plugins jump both ways between Sourcetrail and the editor. [source] ([docs](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#code-editor-plugins))
- No git or diff view was found in the docs.

### How it's built

- C++ and Qt (`QGraphicsView`). [source] ([README](https://github.com/CoatiSoftware/Sourcetrail/blob/master/README.md), [QtGraphicsView.h](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib_gui/qt/graphics/QtGraphicsView.h))
- C/C++ is read by Clang 11, Java by Eclipse JDT, Python by a separate indexer. [source] ([docs](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md#project-setup))
- Storage: one SQLite file. Main tables: `node`, `edge`, `symbol`, `file`, `filecontent`, `source_location`, `occurrence`, `local_symbol`, `component_access`, `error`. The clever part is `occurrence`: it ties **any** element, node or edge, to **any** number of code locations. That is why an edge can show its lines. [source] ([SqliteIndexStorage.cpp, setupTables](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/data/storage/sqlite/SqliteIndexStorage.cpp))
- Locations have a type: token, scope, signature, local symbol, comment, error and more. [source] ([LocationType.h](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/data/location/LocationType.h))
- Full-text search keeps a suffix array per file. [source] ([FullTextSearchIndex.h](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/data/fulltextsearch/FullTextSearchIndex.h))
- **Two own layouts, no library:**
  - *Bucket layout* for the normal view. A small grid. Active symbol in the middle. What uses it goes left, what it uses goes right. Base classes go above, derived ones below. Both-ways goes left. Simple, fast, and always the same shape. [source] ([BucketLayouter.cpp](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/component/controller/helper/BucketLayouter.cpp))
  - *Trail layout* for long chains. The file says "based on Sugiyama dependency graph layouting": remove cycles, give each node a level, add helper nodes, order to reduce crossings. [source] ([TrailLayouter.h](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/component/controller/helper/TrailLayouter.h), [TrailLayouter.cpp](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/component/controller/helper/TrailLayouter.cpp))
- **Bundling keeps it readable.** Many neighbours fold into one node with a count. The number passed for "Referencing Symbols" and "Referenced Symbols" is 10, for base/derived 5, for built-in types 3, for non-indexed ones 2. [source] ([GraphController.cpp, bundleNodes](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/component/controller/GraphController.cpp))
- Above 1000 nodes it asks before drawing, and says the result "could look confusing". [source] ([same file](https://github.com/CoatiSoftware/Sourcetrail/blob/master/src/lib/component/controller/GraphController.cpp))
- Refresh is a button. It re-reads changed files plus the files that depend on them. [source] ([docs, Indexing](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md))
- Other languages: write your own indexer with SourcetrailDB. [source] ([SourcetrailDB](https://github.com/CoatiSoftware/SourcetrailDB))
- Rust: requested in 2017, 61 reactions, second most wanted issue after Go. Never finished. [source] ([issue 422](https://github.com/CoatiSoftware/Sourcetrail/issues/422)). No tool that turns SCIP into a Sourcetrail file was found in one search.

### Status

- **Dead.** GitHub archive since December 2021. Last release 2021.4.19, published 2021-11-30. GPL-3.0. 16,439 stars, 1,687 forks (seen 2026-12-24). [source] ([repo](https://github.com/CoatiSoftware/Sourcetrail))
- Timeline: paid product called Coati from 2016 ([Wikipedia](https://en.wikipedia.org/wiki/Sourcetrail)); free and open source in November 2019; stopped in September 2021 ([AlternativeTo](https://alternativeto.net/software/sourcetrail/about)).
- **Why it went open source (2019), in the makers' words:** "there were just not enough paid customers to adequately compensate the company for its work", and it was hard to sell because not every developer saw its value. ([InfoWorld quoting the makers](https://www.infoworld.com/article/2264662/sourcetrail-code-navigator-now-free-open-source.html))
- After that it lived on donations. A user wrote in November 2020 that not enough people had joined. [opinion] ([toroid.org](https://toroid.org/sourcetrail-future))
- **Why it stopped (2021), in the makers' words:** new jobs after closing the company, then living in different cities. Many tech dependencies that "require constant attention", on several platforms, languages and build systems, so "rather hard to maintain and pick up again". And: "Eventually, we also lost interest". [source] ([their post, 23 September 2021, archived copy](https://web.archive.org/web/20211115131149/https://www.sourcetrail.com/blog/discontinue_sourcetrail/))

### Opinions

- "The ability to navigate who-calls-who and who-implements-who back and forth is invaluable, and the search bar is fantastic." ([HN](https://news.ycombinator.com/item?id=28639862))
- Fewer clicks than an IDE: mouse over the symbol, click once, see who uses it. ([HN](https://news.ycombinator.com/item?id=28734237))
- Against: not much better than an IDE with "go to definition" and "find all references", and **tricky to set up** for a project. ([HN](https://news.ycombinator.com/item?id=28655526))
- Setup again: one person stopped at the point where it asked for a compile database. ([HN](https://news.ycombinator.com/item?id=21570051))
- Wanted: "modifying variable X will affect downstream Y". Users disagree whether Sourcetrail could do that. ([HN](https://news.ycombinator.com/item?id=28637843))
- A tool you need only once in a while is hard to sell. ([HN, maker of code2flow](https://news.ycombinator.com/item?id=28638978))
- Big ask: index on another machine and look at it in the browser. ([issue 134](https://github.com/CoatiSoftware/Sourcetrail/issues/134))
- The makers' own lesson: words do not convince developers, they must feel the benefit, and getting there "should happen as fast as possible". ([HN](https://news.ycombinator.com/item?id=21568106))
- One big graph was tried first and dropped, because code gets too large for it. They moved to one symbol plus its direct neighbours. The same article reports a Sourcetrail survey: 20% to 30% less time reading code. [claim] ([TheServerSide, 2022](https://www.theserverside.com/feature/New-IDE-tools-to-visualize-code-may-accelerate-app-dev/)). Careful: that article also says Sourcetrail reads JavaScript, which the official docs do not list.

### Sources

Linked at each point. Main ones: [repository](https://github.com/CoatiSoftware/Sourcetrail), [manual](https://github.com/CoatiSoftware/Sourcetrail/blob/master/DOCUMENTATION.md), [HN thread on the end](https://news.ycombinator.com/item?id=28637193), [HN thread on open source](https://news.ycombinator.com/item?id=21567556).

---

## 2. Sourcetrail's forks and NumbatUI

### What they show

Same idea and same screen as Sourcetrail. What changed:

| | petermost/Sourcetrail | OpenSourceSourceTrail | NumbatUI (Quarkslab) |
| --- | --- | --- | --- |
| Goal | keep it building and up to date | rebuild the inside | show **any** graph, not only code |
| Languages | C, C++, Java. Python removed | C, C++ | C, C++ but off by default. Python off |
| New | Qt 6, Clang 22, newer C++ and Java, +/- buttons for trail depth | engine as its own process with an HTTP API, plugins for indexers, an MCP server for coding agents | rename nodes, own colours, own tooltips, own commands on a node, file text kept outside the database, bookmark all neighbours at once |
| Last release | 2026.12, 2026-12-20 | 3.0.0, 2026-09-05 | v0.1.1, 2026-10-23 |
| Stars (2026-12-24) | 778 | 231 | 47 |
| State | **alive, slowing down** | **archived 2026-10-25** | alive, calls itself unstable |

Sources: [petermost README](https://github.com/petermost/Sourcetrail/blob/master/README.md), [OpenSourceSourceTrail README](https://github.com/OpenSourceSourceTrail/Sourcetrail/blob/main/README.md) and [releases page with the archive notice](https://github.com/OpenSourceSourceTrail/Sourcetrail/releases), [NumbatUI README](https://github.com/quarkslab/NumbatUI/blob/main/README.md). All [source].

### Members

- Same as Sourcetrail. No read/write split in petermost's edge list. [source] ([Edge.h](https://github.com/petermost/Sourcetrail/blob/master/src/lib/data/graph/Edge.h))
- The MCP server in OpenSourceSourceTrail describes incoming links as "callers, writers, subclasses", but the filter only has `USAGE`. Its own example shows a write and two reads mixed in one list. [source] ([mcp/README.md](https://github.com/OpenSourceSourceTrail/Sourcetrail/blob/main/mcp/README.md))

### Best interactions

- NumbatUI: **custom commands** on a node, for example open a terminal there. **Rename** a node so it says what it means to you. [source] ([README](https://github.com/quarkslab/NumbatUI/blob/main/README.md))
- OpenSourceSourceTrail: four read-only questions for an agent: search symbols, describe one, find references, read source. [source] ([mcp/README.md](https://github.com/OpenSourceSourceTrail/Sourcetrail/blob/main/mcp/README.md))

### How it's built

- petermost: Qt 6, Boost, SQLite, Clang/LLVM 22.1.2, Eclipse JDT. [source] ([README](https://github.com/petermost/Sourcetrail/blob/master/README.md))
- NumbatUI reads the same database format. [Numbat](https://github.com/quarkslab/numbat) (Apache-2.0, 25 stars) is a Python library that writes it. They wrote Numbat because SourcetrailDB had to be compiled and was hard to learn. [docs] ([Quarkslab post](https://blog.quarkslab.com/leveraging-sourcetrail-to-a-mapping-tool-meet-numbat-and-pyrrha.html))

### Status

- petermost, note of 2026-08-01: worked on it full time for almost two years, now has a new customer project, so "development will slow down somewhat". Ready-made builds are for sponsors at $10 a month. [source] ([README](https://github.com/petermost/Sourcetrail/blob/master/README.md))
- A random crash while browsing classes was reported in 2026.6 and is listed as fixed in 2026.10. [source] ([issue 72](https://github.com/petermost/Sourcetrail/issues/72), [README](https://github.com/petermost/Sourcetrail/blob/master/README.md))
- All three are GPL-3.0 or say so (OpenSourceSourceTrail's licence file was not checked).
- Why OpenSourceSourceTrail was archived: not confirmed.

### Opinions

- "Thanks for keeping this alive" is one of the first issues in petermost's fork. ([issue 1](https://github.com/petermost/Sourcetrail/issues/1))
- No independent reviews of NumbatUI found.

### Sources

Linked at each point.

---

## 3. SciTools Understand

The big paid one. Desktop IDE for reading old and large code. All its pages refused to be read directly, so this section rests on **[excerpt]**.

### What it shows

- Levels: "architectures" (your own groupings), folders, files, classes, functions, objects (variables). Many ready graph types, each for one question. ([graph list](https://docs.scitools.com/graphs/index.html))
- A help page maps questions to graphs. "Callers and callees at once" gives **Butterfly**: callers on one side, callees on the other. ([Which graph should I use?](https://docs.scitools.com/help/graphs/which-graph.html))
- **Declaration graph**: what a type or object is made of, few or no edges. ([graph list](https://docs.scitools.com/graphs/index.html))
- Control flow inside a function, UML class diagrams, data flow in, data flow out. ([same](https://docs.scitools.com/graphs/index.html))

### Members

- **Best read/write model in this list.** Every use of a variable is *Set*, *Modify* or *Use*. By their names: written, changed in place, read. (The definitions page could not be opened.) Each has a reverse: Setby, Modifyby, Useby. ([kinds](https://docs.scitools.com/python/kinds.html), [API tutorial](https://support.scitools.com/support/solutions/articles/70000582817-api-tutorial-3-entities-references-and-filters))
- **For Rust it goes further:** Set, Deref Set; Modify, Deref Modify; Use, Deref Use, Borrow Use, Use Implicit. So writing *through* a pointer and only *borrowing* have their own names. ([kinds](https://docs.scitools.com/python/kinds.html)). Whether a mutable borrow has its own kind: not confirmed.
- Variable Tracker graph follows one variable's reads and writes. Listed for C#, C++ and Java, **not Rust**. ([Which graph](https://docs.scitools.com/help/graphs/which-graph.html), [graph list](https://docs.scitools.com/graphs/index.html))
- A Data Members graph exists. ([blog](https://blog.scitools.com/code-browsing-from-graphs/))
- References can be sorted by kind, so you jump straight to the "Use" ones. ([blog](https://blog.scitools.com/debugging-understand-with-understand/))

### Best interactions

- Information Browser: a side panel that lists everything known about the clicked thing. You choose per section: flat or tree, sort by file, name or reference kind. ([docs](https://docs.scitools.com/python/ib.html))
- **Compare graph** between two versions: changed functions blue, new green, removed red. ([blog](https://blog.scitools.com/graphlist/))
- List Browser: collect references into your own list and flag them with colours while you investigate. ([docs](https://support.scitools.com/support/solutions/articles/70000668666-list-browser))
- Filter for unused functions, methods and objects, now for Rust too. ([8.0 release](https://docs.scitools.com/help/release-notes/releases/understand-8-0.html))
- Metrics as heat maps, praised in a consultant's review. [opinion] ([Beningo](https://www.beningo.com/tools-scitools-understand/))

### How it's built

- Own parsers per language. The Rust one does "a full HIR-level analysis" and is set up like Cargo (profile, features, target folder). [claim] ([accuracy notes](https://docs.scitools.com/help/accuracy/per-language-notes.html))
- Storage: own database file; Lattix reads it as `.udb`. [docs] ([Lattix](https://docs.lattix.com/lattix/moduleGuide/C_CPP_Understand.html))
- Layout engine: not confirmed.
- Python API to query the database and write your own graphs. ([graph API](https://docs.scitools.com/python/graph.html))

### Status

- Alive. Version 8.0 on 2026-05-13, Rust is the headline. ([release](https://docs.scitools.com/help/release-notes/releases/understand-8-0.html))
- Price about $100 to $120 a month per user, sold yearly. Free for students, and from build 1258 for projects in a public git repository. ([pricing](https://scitools.com/pricing), [open source licence](https://docs.scitools.com/help/licensing/open-source-license.html))
- User numbers: not confirmed.

### Opinions

- "The best source code referencing tool I've ever used." ([HN, 2014](https://news.ycombinator.com/item?id=8617415))
- "Drastically underrated for figuring out other people's code." ([HN, 2026](https://news.ycombinator.com/item?id=47139133))
- Helped greatly on a large unknown codebase, "but was pricey". ([HN, 2017](https://news.ycombinator.com/item?id=14616316))
- A bit hard for beginners to set up. ([G2](https://www.g2.com/products/understand/reviews), few reviews, some of them rewarded)

### Sources

Linked at each point.

---

## 4. Visual Studio Code Map

A map inside Visual Studio (the big Windows IDE, not VS Code). The nearest thing to Strata's "boxes inside boxes" that a big company ships.

### What it shows

- Boxes inside boxes: solution folder > assembly > namespace > type > member. Click a small arrow on a box to open it in place. [docs] ([map dependencies](https://learn.microsoft.com/en-us/visualstudio/modeling/map-dependencies-across-your-solutions?view=visualstudio))
- Closed boxes: all links between them become one thick link. "The wider the aggregate link, the more dependencies it represents." [docs] ([same](https://learn.microsoft.com/en-us/visualstudio/modeling/map-dependencies-across-your-solutions?view=visualstudio))
- Things outside your solution sit in one "Externals" group, and only the parts you use are shown. [docs] ([same](https://learn.microsoft.com/en-us/visualstudio/modeling/map-dependencies-across-your-solutions?view=visualstudio))
- Code itself is **not** in the map. Double-click opens the editor. [docs] ([browse](https://learn.microsoft.com/en-us/visualstudio/modeling/browse-and-rearrange-code-maps?view=vs-2022))

### Members

- Fields, properties and methods are separate kinds with separate icons and can be filtered separately. [docs] ([same](https://learn.microsoft.com/en-us/visualstudio/modeling/browse-and-rearrange-code-maps?view=vs-2022))
- **Read and write are drawn on the arrow itself.** "This line is solid when the method writes the field, and dashed when the method only reads the field." Blue = field access, purple = call. [docs] ([Microsoft blog, 2014](https://devblogs.microsoft.com/devops/code-map-improvements-in-visual-studio-2013-ultimate-update-3-ctp1/)). The current manual only mentions light blue for field access, so whether the solid/dashed rule still holds today is not confirmed.
- From a method the manual lists "Show Fields This References". For a field it lists only "Show Containing Type", so **no listed way from a field to its users**. [docs] ([map dependencies](https://learn.microsoft.com/en-us/visualstudio/modeling/map-dependencies-across-your-solutions?view=visualstudio))

### Best interactions

- **Show Contributing Links**: click the thick arrow between two boxes and it opens both and shows only the pieces that cause it. [docs] ([browse](https://learn.microsoft.com/en-us/visualstudio/modeling/browse-and-rearrange-code-maps?view=vs-2022))
- By default links that cross boxes appear only for what you selected. [docs] ([same](https://learn.microsoft.com/en-us/visualstudio/modeling/browse-and-rearrange-code-maps?view=vs-2022))
- Build a map by hand: start empty, drag in only what you care about, "Show Related" to grow it. New map from a selection. [docs] ([map dependencies](https://learn.microsoft.com/en-us/visualstudio/modeling/map-dependencies-across-your-solutions?view=visualstudio))
- Put comments on the map. Flag a box for follow-up. Undo. [docs] ([browse](https://learn.microsoft.com/en-us/visualstudio/modeling/browse-and-rearrange-code-maps?view=vs-2022))
- Analyzer that turns groups with circular references red. [docs] ([blog](https://devblogs.microsoft.com/devops/code-map-improvements-in-visual-studio-2013-ultimate-update-3-ctp1/))
- During debugging, a map of the call stack can be drawn. [docs] ([debugger map](https://learn.microsoft.com/en-us/visualstudio/modeling/use-code-maps-to-debug-your-applications?view=visualstudio))

### How it's built

- A map is a DGML file (XML). You can edit it, share it, and restyle it. [docs] ([same](https://learn.microsoft.com/en-us/visualstudio/modeling/browse-and-rearrange-code-maps?view=vs-2022))
- It works from built code: "The completed map shows dependencies only for successfully built code." [docs] ([performance](https://learn.microsoft.com/en-us/visualstudio/modeling/code-maps-performance?view=vs-2022))
- Layouts to pick from: four tree directions, "Quick Clusters", and a plain list, also per box. [docs] ([browse](https://learn.microsoft.com/en-us/visualstudio/modeling/browse-and-rearrange-code-maps?view=vs-2022))
- Layout engine: often said to be Microsoft's MSAGL; not confirmed.

### Status

- Alive. Pages updated 2026-04. Creating maps needs the Enterprise edition; the others can only open them. Current price not checked. [docs] ([map dependencies](https://learn.microsoft.com/en-us/visualstudio/modeling/map-dependencies-across-your-solutions?view=visualstudio))
- A user report says it was missing in Visual Studio 2026 after an upgrade, with a workaround. Seen only as an excerpt. [excerpt] ([Developer Community](https://developercommunity.visualstudio.com/t/Code-Map-is-missing-in-Visual-Studio-202/11003862))

### Opinions

- Few found. One: you need Enterprise to make them, "kind of unfortunate". ([HN](https://news.ycombinator.com/item?id=14623648))
- Another: with tools like this it can be quicker to draw the thing on paper than to get the setup right. ([HN](https://news.ycombinator.com/item?id=31620703))
- Microsoft itself has a page titled "Code maps are slow" and warns that opening all boxes may run out of memory. [docs] ([page](https://learn.microsoft.com/en-us/visualstudio/modeling/code-maps-performance?view=vs-2022))

### Sources

Linked at each point.

---

## 5. JetBrains IDEs (IntelliJ, RustRover and family)

Not one tool but several small ones: Structure view, Find Usages, call hierarchy, diagrams, data flow.

### What it shows

- **Structure view**: one file as a tree of its types, fields and functions. Popup version for quick jumps. [docs] ([structure](https://www.jetbrains.com/help/idea/viewing-structure-of-a-source-file.html))
- **Class diagram**: classes as boxes with switches for fields, methods, properties and dependencies. Ultimate edition only. [excerpt] ([class diagram](https://www.jetbrains.com/help/idea/class-diagram.html))
- **Call hierarchy**: tree of callers or callees. In RustRover since 2026.1. [excerpt] ([what's new](https://blog.jetbrains.com/rust/2026/03/30/whats-new-in-rustrover-2026-1/), [help](https://www.jetbrains.com/help/rust/viewing-structure-and-hierarchy-of-the-source-code.html))
- **Data flow to here / from here**: where a value came from, where it goes. [docs] ([data flow](https://www.jetbrains.com/help/idea/analyzing-data-flow.html))
- No overview of a whole codebase, except module diagrams and a dependency matrix.

### Members

- Structure view in Java: switch fields on or off, show inherited ones in gray, hide non-public ones, sort by name or by visibility, or keep code order. Getter, setter and field can be shown as one property. [docs] ([structure](https://www.jetbrains.com/help/idea/viewing-structure-of-a-source-file.html))
- **Rust, read in the open-source plugin** (the ancestor of RustRover; RustRover itself is closed and may differ): a struct's children are its named fields, an enum's are its variants, a variant's are its fields. `impl` blocks are **separate entries** in the tree, not joined to their struct. [source] ([RsStructureViewModel.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/structure/RsStructureViewModel.kt)). So Strata, which puts members and functions of one type together, already does better here.
- Find Usages has buttons **Show read access** and **Show write access**. [docs] ([Find window](https://www.jetbrains.com/help/idea/find-tool-window.html))
- **The exact Rust rule for read or write is public**, a short file. [source] ([RsReadWriteAccessDetector.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/search/RsReadWriteAccessDetector.kt)):
  - left side of `=` : write
  - left side of `+=` and the like : read and write
  - field in `S { f: 0 }` : write
  - `*x` : look at what is around it
  - everything else : read
  - What that means (worked out from the code): `&mut self.x` and `self.list.push(1)` count as **read**. In Rust that is a lot of real changes missed.
- It also sorts uses into kinds: init struct, init field, method call, argument, pattern, `use` line, and so on. [source] ([RsUsageTypeProvider.kt](https://github.com/intellij-rust/intellij-rust/blob/master/src/main/kotlin/org/rust/ide/search/RsUsageTypeProvider.kt))

### Best interactions

- Group usages by kind of use, not only by file. [docs] ([Find window](https://www.jetbrains.com/help/idea/find-tool-window.html))
- The Structure view colours names by git state: changed blue, new green. [docs] ([structure](https://www.jetbrains.com/help/idea/viewing-structure-of-a-source-file.html))
- "Show Local Changes as UML": a diagram of only what you changed. [docs] ([class diagram](https://www.jetbrains.com/help/idea/class-diagram.html))
- Usages with a similar shape are grouped together. [docs] ([find usages](https://www.jetbrains.com/help/idea/find-highlight-usages.html))

### How it's built

- The IDE's own parser and index. `READ` and `WRITE` are built-in usage types in the platform. [source] ([UsageType.java](https://github.com/JetBrains/intellij-community/blob/master/platform/usageView/src/com/intellij/usages/impl/rules/UsageType.java))
- Diagram layout engine: not confirmed.

### Status

- Alive. Prices and editions not checked, except that class diagrams need Ultimate.

### Opinions

- A Sourcetrail fan was disappointed that JetBrains never built something like it. ([HN](https://news.ycombinator.com/item?id=28639351))
- Class diagram trap: a single class shows no relations until you add other classes by hand. ([support thread](https://intellij-support.jetbrains.com/hc/en-us/community/posts/360010460179/comments/360002801719), excerpt)

### Sources

Linked at each point.

---

## 6. NDepend

For .NET. Graph, matrix, metrics, and a query language over code.

### What it shows

- Assemblies, namespaces, types, members. The first map tries to show "around 1.000 elements", so it picks the level by itself. [docs] ([graph](https://www.ndepend.com/docs/visual-studio-dependency-graph))
- The same data as a **matrix** (DSM): rows and columns are things, a filled cell is a link. [docs] ([DSM](https://www.ndepend.com/docs/dependency-structure-matrix-dsm))

### Members

- Double-click an arrow between two classes: a graph of only the **methods and fields** that cause it. [docs] ([graph](https://www.ndepend.com/docs/visual-studio-dependency-graph))
- Read/write is in the query language: `MethodsUsingMe`, `MethodsAssigningMe`, `MethodsReadingMeButNotAssigningMe`. A detail worth copying: **writes in the constructor are not counted** as assigning. [docs] ([IField](https://ndepend.com/api/NDepend.API~NDepend.CodeModel.IField_properties.html))
- Whether the graph itself draws reads and writes differently: not confirmed.

### Best interactions

- Click anything: **green = uses it, blue = used by it, red = both ways**. Same three colours in graph and matrix (black for both ways in the matrix). [docs] ([graph](https://www.ndepend.com/docs/visual-studio-dependency-graph), [DSM](https://www.ndepend.com/docs/dependency-structure-matrix-dsm))
- Every graph comes from a query you can open and change. [docs] ([graph](https://www.ndepend.com/docs/visual-studio-dependency-graph))
- Changes map: what is new or changed since a chosen older version. [docs] ([same](https://www.ndepend.com/docs/visual-studio-dependency-graph))
- Saved graphs keep the **steps**, not the picture, so they stay right when the code changes. [docs] ([same](https://www.ndepend.com/docs/visual-studio-dependency-graph))
- Cycles in the matrix appear as a red square. Info panel explains a cell in a plain sentence. [docs] ([DSM](https://www.ndepend.com/docs/dependency-structure-matrix-dsm))

### How it's built

- Graph rebuilt in 2020.1. Before that it became unreadable after a few dozen boxes; now thousands. [claim] ([same](https://www.ndepend.com/docs/visual-studio-dependency-graph), excerpt)
- A rule of thumb picks the direction of each inner graph. Boxes with more than 20 children are clustered. [docs] ([same](https://www.ndepend.com/docs/visual-studio-dependency-graph))
- Closed source. Layout and drawing technology: not confirmed.

### Status

- Alive. v2027.1.2 is the current release. [docs] ([purchase](https://www.ndepend.com/purchase)). Prices did not load; other sites disagree, so not confirmed.

### Opinions

- Reviewers like it for team standards; some say it is less useful for one person, and that it took time to learn. ([G2](https://www.g2.com/products/ndepend/reviews), excerpt)

### Sources

Linked at each point.

---

## 7. CppDepend

Same family as NDepend, for C and C++. Short section because most of it is the same.

- **What it shows / members / interactions**: dependency graph, matrix, code queries. Graph rebuilt in 2020.1 with expand/collapse, search, undo. [excerpt] ([isocpp.org](https://isocpp.org/blog/2020/05/cppdepend-v2020.1-released-dependency-graph-completely-rebuilt-cppdepend-on))
- **Rust: beta announced 2026-04-06**, on request by e-mail. Promises queries, matrix and call graph for Rust. How it reads Rust is not said. Field read/write for Rust: not confirmed. [excerpt] ([announcement](https://cppdepend.com/blog/announcing-rust-support-beta/))
- **How it's built**: Clang for C and C++. [excerpt] ([release 2025](https://www.cppdepend.com/cppdepend-version-2025))
- **Status**: alive, 2026.2, 14-day trial. Price about 499 per user per year on a third-party site; not confirmed. ([download](https://cppdepend.com/download), [GetApp](https://www.getapp.com/business-intelligence-analytics-software/a/cppdepend))
- **Opinions**: none found worth quoting.

---

## 8. Structure101 (now part of Sonar)

### What it shows

- The **levelized structure map**. Boxes in rows. Each thing sits above the things it uses. So "up = uses me, down = I use it", and most arrows can be hidden because the position already tells you. [docs] ([LSM](https://www.sonarsource.com/structure101/docs/java/studio/content/restructure101/lsm))
- Double-click opens a box in place, from big parts "down to the lowliest functions". [docs] ([same](https://www.sonarsource.com/structure101/docs/java/studio/content/restructure101/lsm))

### Members

- The page speaks of functions. How fields are shown: not confirmed. Read/write: not confirmed.

### Best interactions

- In normal use only the **wrong-way** arrows are drawn (the ones that go up), plus the arrows of what you selected. [docs] ([same](https://www.sonarsource.com/structure101/docs/java/studio/content/restructure101/lsm))
- Groups that depend on each other in a circle are boxed together as a "tangle". [docs] ([same](https://www.sonarsource.com/structure101/docs/java/studio/content/restructure101/lsm))
- Ctrl-click = spotlight: only this thing and its links. [excerpt] ([UI elements](https://www.sonarsource.com/structure101/docs/java/studio/content/restructure101/uielements))
- Try a move on the map before touching the code; it collects a to-do list. [excerpt] ([LSM](https://www.sonarsource.com/structure101/docs/cpa/studio7/content/restructure101/lsm))

### How it's built

- Closed source. Not confirmed beyond the layout idea above.

### Status

- **No longer sold.** Bought by Sonar, made public in October 2024. Asked if the products are still for sale, the page answers "No." [docs] ([Structure101 page](https://www.sonarsource.com/structure101/), [announcement](https://community.sonarsource.com/t/structure101-joins-sonar/128103))
- The idea lives on in SonarQube: a map of the current architecture, and a wanted architecture that every scan is checked against. Java, C#, JavaScript, TypeScript, Python. Not in the free build. **No Rust.** [excerpt] ([Sonar docs](https://docs.sonarsource.com/sonarqube-server/2026.4/architecture), [project architecture](https://docs.sonarsource.com/sonarqube-server/architecture-analysis/project-architecture))

### Opinions

- A new programmer looked at their own project in it, saw the tangles, fixed them, and "got a lot better". ([HN, 2014](https://news.ycombinator.com/item?id=7956560))
- After the purchase someone wished for a modern, easy version with the same ideas. ([HN, 2024](https://news.ycombinator.com/item?id=42532335))

### Sources

Linked at each point.

---

## 9. Lattix Architect

- **What it shows**: a dependency matrix with rows that open and close. [docs] ([DSM guide](https://docs.lattix.com/lattix/userGuide/Working_with_the_Dependency_Structure_Matrix_DSM.html))
- **Members**: member-level reading is a **switch**. Off: the smallest thing is a file or class. On: "the leaf level for language modules will generally go down to the method or data members." [docs] ([same](https://docs.lattix.com/lattix/userGuide/Working_with_the_Dependency_Structure_Matrix_DSM.html)). A link to data is one of three kinds: member, global, enum. No read/write kind is listed on the page checked. [docs] ([C++ module](https://docs.lattix.com/lattix/moduleGuide/C_CPP_Understand.html))
- **Best interactions**: reorder so layers and circles become visible; every edit can be undone and is kept in a work list. [docs] ([DSM guide](https://docs.lattix.com/lattix/userGuide/Working_with_the_Dependency_Structure_Matrix_DSM.html))
- **How it's built**: can read Understand's database instead of parsing itself. [docs] ([C++ module](https://docs.lattix.com/lattix/moduleGuide/C_CPP_Understand.html)). The rest is closed.
- **Status**: alive, docs list a "Release 2026". Rust is not in the module list. Price not confirmed. [docs] ([docs home](https://docs.lattix.com/))
- **Opinions**: none found.

---

## 10. Source Insight

A Windows code editor that people buy for reading large C code.

### What it shows

- Three panels that follow your cursor, no clicks needed. [docs] ([feature details](https://www.sourceinsight.com/feature-details/))
  - **Context Window**: the definition of whatever the cursor is on. For a variable it digs through to its struct.
  - **Relation Window**: calls, class tree, struct members or references, as a graph or outline.
  - **Symbol Window**: outline of the file.

### Members

- You choose which relation is shown **per kind of thing**: functions show calls, classes show inheritance, variables can show their type's references. [excerpt] ([Relation Window Options](https://www.sourceinsight.com/doc/v4/userguide/Manual/Command_Reference/Relation_Window_Options.htm))
- Three calls from the same function become one box with three entries. [excerpt] ([same](https://www.sourceinsight.com/doc/v4/userguide/Manual/Command_Reference/Relation_Window_Options.htm))
- Read/write split: none found.

### Best interactions

- Names are styled by **their scope and declared type**, not only by keyword. [docs] ([feature details](https://www.sourceinsight.com/feature-details/))
- An overview strip in place of the scroll bar. [docs] ([same](https://www.sourceinsight.com/feature-details/))

### How it's built

- Own loose parser and own symbol database, updated while you work, **no build needed**. [docs] ([same](https://www.sourceinsight.com/feature-details/))
- The manual warns that "References" is by far the slowest relation on very large projects. [excerpt] ([Speeding Up](https://www.sourceinsight.com/doc/v4/userguide/Manual/Concepts/Speeding_Up_Program_Features.htm))

### Status

- Alive. 4.0.0150 on 2026-02-06. $239 once for one user, 30-day trial, Windows only. [excerpt] ([updates](https://www.sourceinsight.com/updates/), [shop](https://www.sourceinsight.com/shop/))

### Opinions

- Worked on codebases so large that proper IDEs could not open them. ([HN](https://news.ycombinator.com/item?id=8909588), [HN](https://news.ycombinator.com/item?id=46715320))
- "Did wonders" on a monorepo that was otherwise "impossible to understand". ([HN, 2026](https://news.ycombinator.com/item?id=46715578))

### Sources

Linked at each point.

---

## 11. Doxygen with Graphviz

Makes a website from code and its comments.

- **What it shows**: per class an inheritance graph and a collaboration graph, per file an include graph, per function call and caller graphs, per folder a folder graph. Each is a **separate small picture**; boxes link to pages. [docs] ([diagrams](https://www.doxygen.nl/manual/diagrams.html))
- **Members**: the arrow between two classes carries the **name of the member** that causes it, purple and dashed. [docs] ([same](https://www.doxygen.nl/manual/diagrams.html)). With `UML_LOOK`, fields and methods are listed inside the box, at most 10 of each by default. No read/write. [source] ([config.xml](https://github.com/doxygen/doxygen/blob/master/src/config.xml))
- **Best interactions**: almost none; zoom and pan if `INTERACTIVE_SVG` is on. [source] ([same](https://github.com/doxygen/doxygen/blob/master/src/config.xml))
- **How it's built**: own parser, optional Clang help. Layout by Graphviz `dot`. A graph stops at **50 nodes** by default, and a cut-off box gets a red border. Call graphs are off by default because they "significantly increase the time of a run". [source] ([same](https://github.com/doxygen/doxygen/blob/master/src/config.xml))
- **Status**: alive, 1.18.0 on 2026-08-13, free and open source. [docs] ([download](https://www.doxygen.nl/download.html)). Rust support: none seen in the pages read. Stars: not confirmed.
- **Opinions**: not searched.

---

## 12. Eclipse (Java tools)

- **What it shows**: outline, call hierarchy, type hierarchy, search. Trees, not maps.
- **Members**: the call hierarchy works on a **field** too. Setting "Field Accesses": "Read or write accesses, or both". [docs] ([Call Hierarchy](https://help.eclipse.org/latest/topic/org.eclipse.jdt.doc.user/reference/views/ref-call-hierarchy.htm)). Java Search can look for only read or only write access. [excerpt] ([Java Search](https://help.eclipse.org/latest/topic/org.eclipse.jdt.doc.user/concepts/concept-java-search.htm))
- A Sourcetrail user named this as the thing to copy: it marks each use R, W or RW. [opinion] ([issue 33](https://github.com/CoatiSoftware/Sourcetrail/issues/33))
- **Best interaction**: start the call tree at a field, show only the writes, and keep opening callers from there.
- The setting is hidden in a small menu; someone wrote a blog post only to explain where it is. ([post](https://hendrixjoseph.github.io/how-to-find-all-assignments-to-a-variable-in-eclipse/), excerpt)
- **How it's built**: Eclipse JDT, the same reader Sourcetrail uses for Java.
- **Status**: alive, free. Exact newest version not confirmed.

---

## 13. Imagix 4D

An older paid tool for C and C++. Its member view is the clearest found.

- **What it shows**: up to ten ready views (calls, includes, classes, data), as charts you grow by clicking arrowheads on a box. [docs] ([structure views](https://www.imagix.com/user_guide/structure-views.html))
- **Members, the best example here**: for one class, a picture "External Functions Using Member Variables". Outside functions on one side, the class's variables on the other. **Aqua line = sets, orange line = reads.** Functions are blue squares, variables green triangles, calls red. A second picture does the same for member functions. [docs] ([Analyzing the Use of Class Members](https://www.imagix.com/appnotes/analyzing-class-use-members.html))
- An empty left side means nobody outside touches the variables directly, which is a useful answer by itself. [docs] ([same](https://www.imagix.com/appnotes/analyzing-class-use-members.html))
- **Best interactions**: hide one kind and its links go too. Colour boxes by a metric. [docs] ([structure views](https://www.imagix.com/user_guide/structure-views.html)). It also tracks writes made through pointers. [excerpt] ([data flow](https://www.imagix.com/user_guide/task-flow-checks.html))
- **How it's built**: closed source. Not confirmed.
- **Status**: site is up. Last release and price not confirmed.
- **Opinions**: none found.

---

## 14. CodeSonar

A bug finder, not an explorer. It has a map as an extra.

- **What it shows**: call graph from folders to files to functions, in the browser. Box size = lines of code. Several layouts you can switch live: tree, map, circuit, cluster, flow, radial. Uses the graphics card. [claim, 2012] ([GrammaTech](https://grammatech.com/?p=6943), [node sizes](https://grammatech.com/?p=6919), excerpt)
- **Members**: not confirmed.
- **Best interaction**: lay warnings and metrics over the map. [claim] ([same](https://grammatech.com/?p=6943))
- **Status**: still offered, for example [by AdaCore](https://www.adacore.com/codesonar). Price not confirmed.
- **Opinions**: none found. Little to learn here beyond the overlay.

---

## Comparison

"?" = not confirmed.

| Tool | Smallest thing on the map | Fields apart from functions | Reads apart from writes | Real code | Layout | Where the links come from | State |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sourcetrail | member | colour only, mixed in access groups | **no** | side by side | own: grid around one symbol; layers for trails | Clang, JDT, SQLite | dead 2021 |
| petermost fork | member | same | **no** | side by side | same | Clang 22, JDT | alive, slowing |
| NumbatUI | anything | same | ? | side by side | same | your own data through Numbat | alive, unstable |
| Understand | member | yes, own graph | **yes: Set, Modify, Use; more for Rust** | ? | ? | own parsers | alive, about $100+/month |
| Code Map (Visual Studio) | member | yes, icons and filters | **yes: solid or dashed line** (2014 source) | opens the editor | trees, clusters, list | built code | alive, Enterprise only |
| JetBrains | member | yes, switch | **yes: two buttons** | it is the editor | ? | own parser | alive |
| NDepend | member | yes | **yes, in queries**; in the graph ? | ? | own rules, clusters over 20 | .NET code | alive, paid |
| CppDepend | ? | ? | ? | ? | same family | Clang; Rust ? | alive, paid |
| Structure101 | function | ? | ? | ? | **rows, users above used** | ? | no longer sold |
| Lattix | member, if switched on | data is its own kind | none listed | ? | matrix | own or Understand | alive, paid |
| Source Insight | member | yes, by text style | none found | it is the editor | ? | own loose parser | alive, $239 |
| Doxygen | class (members as labels) | listed in the box | no | separate page | Graphviz | own parser | alive, free |
| Eclipse | member | yes | **yes: R / W / both** | it is the editor | tree | JDT | alive, free |
| Imagix 4D | member | yes, shape and side | **yes: two line colours** | ? | chart, rows | ? | ? |
| CodeSonar | function | ? | ? | ? | six to pick from | ? | alive, paid |
| **Strata today** | member and code | **yes, two parts per type** | **not yet** | **inside the map** | own | rust-analyzer and `syn` | |

---

## Checked for Strata: can read and write come from what we already have?

Looked up because it decides how the most wanted feature could be built. State of the sources on 2026-12-24.

- SCIP **has** a place for it: `ReadAccess` and `WriteAccess` in the role of each occurrence. [source] ([scip.proto](https://github.com/sourcegraph/scip/blob/main/scip.proto))
- rust-analyzer's SCIP export **does not fill it**. It only ever sets `Definition`. [source] ([scip.rs](https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/src/cli/scip.rs))
- rust-analyzer **does know it inside**, for fields and local variables: `ReferenceCategory::READ / WRITE`. It hands it out through the editor protocol (document highlight). [source] ([search.rs](https://github.com/rust-lang/rust-analyzer/blob/master/crates/ide-db/src/search.rs), [to_proto.rs](https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/src/lsp/to_proto.rs))
- But its rule is rough, and says so: "FIXME: This is not terribly accurate." Everything inside the left side of an assignment counts as written. From reading the code: in `list[self.i] = 1` the `i` counts as written, which is wrong. `S { f: 0 }`, `&mut self.x` and `self.x.push(1)` count as read. [source] ([same](https://github.com/rust-lang/rust-analyzer/blob/master/crates/ide-db/src/search.rs))
- So the likely way: SCIP says *which field* a name is, and `syn`, which Strata already uses, says *what is happening around it*. The JetBrains rule file is a good start; `&mut` has to be added.
- The hard case is `self.list.push(1)`. Syntax alone cannot tell if `push` changes the list. For functions in the project itself, the `&mut self` in their first line answers it. For outside ones: open question. Better to show "used through a function" than to guess.
- Also to check: `syn` does not look inside macros, so a member used in `println!(...)` or `vec![...]` needs its own rule. Most of those are reads.

---

## Ideas worth taking

Most useful first. Each with the tool it comes from.

1. **Mark each use of a member as read, written, or both.** From Understand, Eclipse, Imagix, JetBrains. For Rust, borrow Understand's finer steps: written, changed in place, only read, borrowed.
2. **Show it on the arrow, not only in a list.** Solid = writes, dashed = reads (Visual Studio). Or two colours (Imagix). Line style is the safer choice, because Strata already uses colour for members and functions.
3. **Sort "used by" into writes first, then reads**, with a count for each: "3 write, 12 read". From JetBrains and Understand. Do not hide it: in Eclipse it sits in a small menu, and someone had to write a blog post to say where.
4. **Count "created here" apart from "changed here".** NDepend leaves constructors out of "who assigns this". In Rust the match is `S { field: ... }`. Then a member that is only ever set at creation stands out.
5. **Click an arrow, get the lines behind it.** Sourcetrail, and "Show Contributing Links" in Visual Studio, and double-click in NDepend. For a thick arrow between folders: open both ends and show only the parts that cause it.
6. **Follow a path.** Sourcetrail's custom trail: from this to that, or everything that leads here, with a depth limit.
7. **"Who from outside touches this type's members?"** as one picture. Imagix. An empty side is an answer too.
8. **Let position say who uses whom.** Structure101 puts users above used, Sourcetrail puts users left and used right. Then most arrows can stay hidden. Structure101 draws only the ones that go the wrong way.
9. **Fold many neighbours into one box with a count.** Sourcetrail folds at about 10. Doxygen's red border is the poor version: it says something was cut but not what.
10. **Say how many members are hidden** on the arrow that opens a box. Sourcetrail.
11. **Same colour for the arrow and for what it points at.** Sourcetrail. Nothing to learn twice.
12. **One mode for "in this file's order", one for "by name".** JetBrains. Sourcetrail users still ask for sorted members.
13. **Clickable types inside the hover box.** Sourcetrail.
14. **A panel that follows the cursor with no click.** Source Insight's Context Window.
15. **Changed things as their own small map**: only what changed and its direct neighbours. JetBrains "Local Changes as UML", Understand's compare (new green, changed blue, removed red). Strata marks changed lines, and marks the line above a removed one, but does not show what was removed. A deleted file leaves no mark (`src/changes.rs`).
16. **Save the steps, not the picture.** NDepend. A saved view stays right after the code changes.
17. **Collect findings while reading.** Understand's lists with colour flags, Sourcetrail's bookmarks with a comment, comments on the map in Visual Studio.
18. **Striped = not from this project.** Sourcetrail.
19. **Let an agent ask the same questions.** OpenSourceSourceTrail did it with four read-only tools on top of an HTTP interface. Strata already has a small server.
20. **Fuzzy search that shows the kind of each result.** Sourcetrail. Users praise it by name.

## Mistakes to avoid

1. **One picture of everything.** Sourcetrail tried it and dropped it. NDepend's old graph broke after a few dozen boxes. Strata gets away with it only because far out it shows less. Keep that rule strict.
2. **Letting the graph grow without a limit.** Sourcetrail warns at 1000 nodes, NDepend aims for about 1000, Doxygen cuts at 50. Decide what happens before it happens.
3. **Hard setup.** A complaint that comes back in several Sourcetrail threads. Strata runs with one command today. Protect that.
4. **Needing a successful build.** Visual Studio's map shows only code that built. While you are writing, code is often broken. How Strata behaves then is worth testing.
5. **A single "uses" link for everything.** Sourcetrail's data had one kind for all variable use, so the wish from 2016 could never be added on the screen alone. Record the kind of use from the start, even if nothing shows it yet.
6. **Calling a guess a fact.** rust-analyzer's own rule for writes is marked as inaccurate. If Strata cannot tell, it should say so.
7. **Mixing fields and functions.** Sourcetrail groups by public/private and leaves the split to colour. Strata already does this better. Keep it.
8. **Splitting a type from its `impl`.** The open JetBrains Rust plugin does, and you lose the whole.
9. **Too many views.** Understand needs a help page to pick a graph. Better one map that answers more.
10. **Hiding the best feature in a menu.** Eclipse's read/write switch.
11. **A tool you open twice a year.** The makers said too few people paid. A user who builds a similar tool thinks this is why: useful once in a while is hard to sell. A map that updates on each save, next to the editor, is a reason to keep it open.

## Could not be confirmed

- Whether Visual Studio still draws field writes solid and reads dashed today.
- Whether Understand has its own kind for `&mut` borrows, and what it does with `list.push()`.
- Layout engines of Understand, Visual Studio, JetBrains and NDepend.
- How RustRover (closed source) decides read or write. Only the older open plugin was read.
- How CppDepend reads Rust.
- How Structure101 shows fields.
- Current prices of NDepend, CppDepend, Lattix, Imagix and JetBrains. Stars for Doxygen.
