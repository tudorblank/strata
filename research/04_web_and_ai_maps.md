# Web and AI code maps

Tools from about 2020 to 2026 that turn a codebase into maps, diagrams or guided explanations.
Also the zoomable architecture-diagram tools.

**How to read this**

- Everything was looked up on 24 December 2026. Star counts and install counts are from that day.
- "Maker says" means a claim from the tool's own page. It was not tested. No tool was installed or run.
- "Seen in the source" means the public source file was read.
- "Opinion" means one person's comment. It is not a fact about the tool.
- "Not confirmed" means no reliable source was found.
- Star counts show attention, not use or quality. They come from each GitHub repository page's public data. Install counts come from the VS Code Marketplace page, download counts from npm.
- "Our reading" marks a conclusion drawn here, not something a source says.

**The short version**

1. The field split in two. One group lets a language model draw the arrows. The other group takes arrows from code analysis and lets a model only write names and sentences. CodeBoarding was built the second way on purpose. GitDiagram started the first way and now checks every arrow against the code. CodeViz went the other way, because exact graphs were too noisy.
2. Fields are the weak spot almost everywhere. In the open tools whose source was checked, fields are either missing (CodeBoarding), found but not shown (Understand Anything), or stored without a visible "used here" (GitNexus). No map was found that lists "read here / written here" for a field. The closed tools could not be checked.
3. The closest tool to Strata is CBM Lens (section 5). Then Nogic (11) and Understand Anything (4).
4. The best guided tours are in the diagram tools: Ilograph, IcePanel, LikeC4. They are simple lists of steps that move the camera.
5. The complaint seen most often in the user threads: too many boxes and lines at once.

---

## 1. Codemaps (Windsurf, now Devin Desktop)

**What it shows.** One map per question, not a map of the whole project. You type a question or pick a suggested topic. An agent looks through the code and makes a nested list of steps, plus a drawn version of the same thing. It shows "the order in which code and files are executed". A click on a step opens that file and function. [docs](https://docs.devin.ai/desktop/codemaps.md) [launch post](https://cognition.com/blog/codemaps)

**Where the graph comes from.** A language model agent. At launch you could pick a fast model or a smarter one. The launch post does not say if a language server helps. The makers wrote that they had not yet measured how much it improves their agents on hard tasks. [launch post](https://cognition.com/blog/codemaps)

**Members.** Fields are not mentioned. Not confirmed.

**Guided parts and change.**
- Each group has a "trace guide": a longer text that says what ties these lines together. It opens with "See more". [launch post](https://cognition.com/blog/codemaps)
- Suggested topics come from where you have just been in the code. [docs](https://docs.devin.ai/desktop/codemaps.md)
- You can share a map as a link. For company teams this is off until an admin turns it on, because shared maps are stored on the maker's servers. [docs](https://docs.devin.ai/desktop/codemaps.md)
- A map is a snapshot. It does not follow the code. A co-author's answer to this was: just run it again. [HN](https://news.ycombinator.com/item?id=45817488)

**How it's built.** Closed source. Not confirmed.

**Status and privacy.** Active. Launched 4 November 2025. Windsurf's docs now live under Devin Desktop. Code goes to a model. The post says it "respects ZDR", which usually means zero data retention. The post does not spell it out. Price for Codemaps alone: not confirmed. The same feature is also in DeepWiki, according to a co-author. [HN](https://news.ycombinator.com/item?id=45816332)

**Opinions.**
- Rerunning is easy, "but is it easy to discover that I need to?" [HN](https://news.ycombinator.com/item?id=45818355)
- The side panel was "FAR too small" for a map. [HN](https://news.ycombinator.com/item?id=45814817) The docs now say maps open as editor tabs in one mode.
- Knowing what connects to what "means nothing without business context". [HN](https://news.ycombinator.com/item?id=45815503)
- A defence of the model approach: static tools show everything, and "look like machine code themselves". A model can judge what to leave out. [HN](https://news.ycombinator.com/item?id=45816426)

**Sources.** [docs](https://docs.devin.ai/desktop/codemaps.md) · [launch post](https://cognition.com/blog/codemaps) · [HN 45817488](https://news.ycombinator.com/item?id=45817488) · [HN 45816332](https://news.ycombinator.com/item?id=45816332) · [HN 45818355](https://news.ycombinator.com/item?id=45818355) · [HN 45814817](https://news.ycombinator.com/item?id=45814817) · [HN 45815503](https://news.ycombinator.com/item?id=45815503) · [HN 45816426](https://news.ycombinator.com/item?id=45816426)

## 2. DeepWiki

**What it shows.** A wiki per repository: pages of text, architecture diagrams, links to source lines, and a question box. Overview pages come first, child pages go deeper. It is a book, not a map you zoom. [docs](https://docs.devin.ai/work-with-devin/deepwiki.md)

**Where the graph comes from.** A language model writes the pages. The docs mention "cluster-based planning" that decides which pages exist. How the clusters are made is not explained.

**Members.** In the editor version you hover over a symbol and open a longer explanation. This works for functions, variables and classes. Fields are not named. [docs](https://docs.devin.ai/desktop/deepwiki.md)

**Guided parts and change.**
- You can steer it with a hand-written file, `.devin/wiki.json`. It holds notes ("this folder matters most") and an exact list of pages, each with a title, a purpose and a parent. If the file exists, only those pages are made. Limits: 30 pages (80 for companies), 100 notes. [docs](https://docs.devin.ai/work-with-devin/deepwiki.md)
- The docs admit a "classic large repository problem": only some folders get documented. The steering file is the fix they offer.
- Showing a diff on the wiki: not confirmed.

**How it's built.** Closed. An open copy exists: [deepwiki-open](https://github.com/AsyncFuncAI/deepwiki-open), MIT, 18,660 stars.

**Status and privacy.** Active. Free for public GitHub repositories. Private ones need a Devin account. Low effort is free. Medium and high effort cost credits. The analysis runs on the maker's servers. [docs](https://docs.devin.ai/work-with-devin/deepwiki.md)

**Opinions.**
- A person who knows LLVM found the main pipeline diagram wrong, with important parts missing. Their guess: it follows very large files instead of important ones. [HN](https://news.ycombinator.com/item?id=45020628)
- A maintainer finds it very useful for volunteers, but has caught it making things up "far more than once", because it trusted a name that no longer matched what the code does. [HN](https://news.ycombinator.com/item?id=45020956)
- Another found "very subtly incorrect" text, the kind that hurts a month later. [HN](https://news.ycombinator.com/item?id=45021550)
- The diagrams are "too handwavy to be useful". [HN](https://news.ycombinator.com/item?id=45020036)

**Sources.** [docs](https://docs.devin.ai/work-with-devin/deepwiki.md) · [docs](https://docs.devin.ai/desktop/deepwiki.md) · [deepwiki-open](https://github.com/AsyncFuncAI/deepwiki-open) · [HN 45020628](https://news.ycombinator.com/item?id=45020628) · [HN 45020956](https://news.ycombinator.com/item?id=45020956) · [HN 45021550](https://news.ycombinator.com/item?id=45021550) · [HN 45020036](https://news.ycombinator.com/item?id=45020036)

## 3. Google Code Wiki

**What it shows.** A generated wiki per public repository, with architecture, class and sequence diagrams, and a chat. Text links go to files, classes and functions. [Google blog](https://developers.googleblog.com/introducing-code-wiki-accelerating-your-code-understanding/)

**Where the graph comes from.** Gemini. The exact method is not described. The Register also notes the post "has only brief details of how Code Wiki works". [The Register](https://www.theregister.com/2025/11/17/google_previews_code_wiki/)

**Members.** Not confirmed.

**Guided parts and change.** Maker says it scans everything and rewrites the docs after each change. Seeing what changed in the wiki itself: one reader asked for exactly that. [HN](https://news.ycombinator.com/item?id=45929546)

**How it's built.** Closed. Not confirmed.

**Status and privacy.** Public preview since November 2025, public repositories only. A version for private code was announced with a waitlist. Whether it shipped: not confirmed.

**Opinions.** A reader who knows Vue called it an "educated guess", both too vague and too specific, and very long. It also did not say that the repository was obsolete. [The Register](https://www.theregister.com/2025/11/17/google_previews_code_wiki/)

**Sources.** [Google blog](https://developers.googleblog.com/introducing-code-wiki-accelerating-your-code-understanding/) · [The Register](https://www.theregister.com/2025/11/17/google_previews_code_wiki/) · [HN 45929546](https://news.ycombinator.com/item?id=45929546)

## 4. Understand Anything

**What it shows.** Three steps of zoom:
1. Overview: a few layers (API, service, data, UI and so on).
2. Inside a layer: folder boxes, with files in them.
3. A node: summary, links, and the source code in a viewer.

There is also a second view that maps code to business steps. [README](https://github.com/KnowifyLab/Understand-Anything)

**Where the graph comes from.** A mix. Tree-sitter finds functions, types, imports and calls. A model writes the summaries, layers and tours. The README says the structural half gives the same result every run. [README](https://github.com/KnowifyLab/Understand-Anything)

Tree-sitter reads syntax only. It does not know types. For Rust, the extractor records a method call as text, such as `self.validate`. [rust-extractor.ts](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/core/src/plugins/extractors/rust-extractor.ts)

**Members.** Checked in the source:
- The Rust extractor does collect field names of a struct, and enum variants, into a list called `properties`.
- The graph has 27 kinds of nodes. None is a field. [types.ts](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/core/src/types.ts)
- The side panel file has no mention of properties, members or fields. [NodeInfo.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/NodeInfo.tsx)
- So fields are found and then not shown, and uses of a field are not linked.

**Guided parts and change.**
- **Tours.** An ordered list. Each step has a title, a text, a set of nodes to light up, and sometimes a short language lesson. There are dots, back, next, and a progress bar. The camera moves to the lit nodes ([GraphView.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/GraphView.tsx)). [LearnPanel.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/LearnPanel.tsx)
- **A tour without AI.** The source also has a plain method: start at nodes nobody points to, sort by dependency, then group by layer. [tour-generator.ts](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/core/src/analyzer/tour-generator.ts)
- **File lessons.** A file can be split into explained line ranges, and a range can point back to its tour step.
- **Path finder.** Pick two things and get the shortest path. It walks arrows in both directions, so the answer is "connected", not "calls". [PathFinderModal.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/PathFinderModal.tsx)
- **Diff.** Two colours: changed, and affected by the change, each with a count. [DiffToggle.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/DiffToggle.tsx)
- **Out-of-date banner.** It compares the commit the map was made from with the current one. It can say fresh, dirty, stale or unknown, and gives the reason when it does not know. [StalenessBanner.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/StalenessBanner.tsx)
- **Three reading levels:** overview, learn, deep dive.
- **Team notes** on any file, function or class, and a comment on each pull request. Paid only. [cloud.md](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/docs/cloud.md)

**How it's built.** React, React Flow, ELK, dagre and d3-force. Louvain grouping comes from graphology. The graph is one JSON file. [package.json](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/package.json)

A design note explains why they left dagre: with 50 or more boxes in one rank, the row became thousands of pixels wide and unreadable. Their fix is worth reading in full:
- Lay out the folder boxes first. Lay out what is inside a box only when you open it, zoom in, or search for something in it.
- Remember the size of an opened box, so it does not jump next time.
- Join all arrows between two boxes into one thick arrow with a number. Opening a box splits it again, without moving anything.
- Lighting things up never triggers a new layout.

[design note](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/docs/superpowers/specs/2026-05-03-graph-layout-scaling-design.md)

**Status and privacy.** Active. MIT. 97,534 stars, created March 2026. Runs on your computer, but the analysis uses the AI tool you connect, so code goes there unless the model is local. Viewing a finished map needs no AI. The optional cloud costs $5 a month, or $10 per person for teams. [cloud.md](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/docs/cloud.md)

**Opinions and reports.**
- User reports, now closed: the page became unusable with a large graph ([#14](https://github.com/KnowifyLab/Understand-Anything/issues/14)), boxes sat in one straight line ([#27](https://github.com/KnowifyLab/Understand-Anything/issues/27)), a layer with over 100 items froze the page ([#102](https://github.com/KnowifyLab/Understand-Anything/issues/102)), and token use was very high ([#46](https://github.com/KnowifyLab/Understand-Anything/issues/46)).
- One person asked if it "looks pretty/makes cool screenshots but has no actual value". [HN](https://news.ycombinator.com/item?id=47977910)
- A big graph with hundreds of tangled nodes is "the kind of learning I try to avoid". Better to ask "where do I start?" [HN](https://news.ycombinator.com/item?id=47979798)
- The same information would fit on one screen as a nested list. [HN](https://news.ycombinator.com/item?id=47983454)
- Some commenters doubted the star numbers. Others said the odd pattern was only rounding by the chart site. This is not settled, so do not lean on the number. [HN](https://news.ycombinator.com/item?id=47982441)

**Sources.** [README](https://github.com/KnowifyLab/Understand-Anything) · [rust-extractor.ts](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/core/src/plugins/extractors/rust-extractor.ts) · [types.ts](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/core/src/types.ts) · [NodeInfo.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/NodeInfo.tsx) · [GraphView.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/GraphView.tsx) · [LearnPanel.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/LearnPanel.tsx) · [tour-generator.ts](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/core/src/analyzer/tour-generator.ts) · [PathFinderModal.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/PathFinderModal.tsx) · [DiffToggle.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/DiffToggle.tsx) · [StalenessBanner.tsx](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/src/components/StalenessBanner.tsx) · [cloud.md](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/docs/cloud.md) · [package.json](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/understand-anything-plugin/packages/dashboard/package.json) · [design note](https://github.com/KnowifyLab/Understand-Anything/blob/HEAD/docs/superpowers/specs/2026-05-03-graph-layout-scaling-design.md) · [#14](https://github.com/KnowifyLab/Understand-Anything/issues/14) · [#27](https://github.com/KnowifyLab/Understand-Anything/issues/27) · [#102](https://github.com/KnowifyLab/Understand-Anything/issues/102) · [#46](https://github.com/KnowifyLab/Understand-Anything/issues/46) · [HN 47977910](https://news.ycombinator.com/item?id=47977910) · [HN 47979798](https://news.ycombinator.com/item?id=47979798) · [HN 47983454](https://news.ycombinator.com/item?id=47983454) · [HN 47982441](https://news.ycombinator.com/item?id=47982441)

## 5. CBM Lens (part of codebase-memory-mcp)

This is the closest match to Strata that was found.

**What it shows.** Several workspaces:
- **Architecture:** folders are nested platforms, files are blocks on them, arrows are relations. It is a 3D map.
- **Explore:** a file tree and the real source. Beside it: what depends on this file, and callers, calls, references and tests of the name under the cursor.
- **Galaxy:** a 3D graph. You load neighbours one layer at a time.
- **Behavior:** pick a start and an end, and see the call path with the source lines.
- **Coverage:** what was read fully, partly, or skipped.

[README](https://github.com/DeusData/codebase-memory-mcp)

**Where the graph comes from.** Tree-sitter plus its own small type resolver, written in C and modelled on language servers. It includes Rust: `use` paths, `impl` blocks, trait methods, struct fields, generics. It is not rust-analyzer itself. When a call target is not proven, the arrow gets the weaker kind `USAGE` instead of `CALLS`. [README](https://github.com/DeusData/codebase-memory-mcp)

**Members.** `Field` is a node kind and `WRITES` is an arrow kind, in the README's list. How fields look in Lens, and whether Rust fields get `WRITES` arrows, is not confirmed.

**Guided parts and change.**
- No tours were found.
- A view can be bookmarked by link, with the project and workspace in the address.
- It re-reads in the background when git files change.
- One editable decision document per project.
- Showing changed lines on the map: not confirmed.

**How it's built.** React and three.js, with Monaco for source. The engine is C. Served on your own computer only. An optional small AI model runs inside the browser. [package.json](https://github.com/DeusData/codebase-memory-mcp/blob/HEAD/graph-ui/package.json) [UI README](https://github.com/DeusData/codebase-memory-mcp/blob/HEAD/graph-ui/README.md)

**Status and privacy.** Active. Lens is an open beta, v0.0.1. MIT. About 50 thousand stars for the whole project. Code stays on the machine.

**Honesty rules worth copying.** The README says each panel names where its facts come from, that gaps are shown as gaps, that big views state how much they left out, and that moving arrows show direction, not real execution.

**Opinions and reports.** Wrong or missing arrows in Rust, reported by users:
- Calls through a field whose type is in a neighbour crate were missing. Closed. [#3134](https://github.com/DeusData/codebase-memory-mcp/issues/3134)
- A call on an outside type was tied to a project method with the same name. Open. [#3007](https://github.com/DeusData/codebase-memory-mcp/issues/3007)
- A call could match a crate that this crate does not even depend on. Open. [#3153](https://github.com/DeusData/codebase-memory-mcp/issues/3153)

Our reading: these are the errors you get when you copy a compiler's rules instead of asking the compiler.

**Sources.** [README](https://github.com/DeusData/codebase-memory-mcp) · [package.json](https://github.com/DeusData/codebase-memory-mcp/blob/HEAD/graph-ui/package.json) · [UI README](https://github.com/DeusData/codebase-memory-mcp/blob/HEAD/graph-ui/README.md) · [#3134](https://github.com/DeusData/codebase-memory-mcp/issues/3134) · [#3007](https://github.com/DeusData/codebase-memory-mcp/issues/3007) · [#3153](https://github.com/DeusData/codebase-memory-mcp/issues/3153)

## 6. GitNexus

**What it shows.** One graph of folders, files, types, functions and fields. Three layouts: force, layers, rings. A file tree on the left, code and chat on the right. "Focus depth" shows only what is within a few steps of the selected thing. [graph.json](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-web/src/locales/en/graph.json)

**Where the graph comes from.** Tree-sitter plus its own type resolution. No model is needed for the graph. It publishes tables of what resolves, what is missed and what points to the wrong place, per language. In its small Rust set: 8 right, 0 wrong. The rest does not apply. The authors say this is not a full test. [audit](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/docs/languages/receiver-resolution-audit.md) Known Rust limits are listed too, such as macros. [Rust gaps](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/docs/languages/rust-ingestion-gaps.md)

**Members.** The best model on paper. Fields are nodes (`Property`), with `HAS_PROPERTY` and `ACCESSES` arrows, kept apart from `HAS_METHOD`. [ARCHITECTURE.md](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/ARCHITECTURE.md) But the web page's filter list only knows six arrow kinds, and `ACCESSES` is not one of them. [constants.ts](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-web/src/lib/constants.ts) Our reading: field uses are there for the AI tools, and are probably not visible on the map.

**Guided parts and change.**
- "Processes": ready-made lists of steps from a start point, sorted by length, each one can be lit up. [ProcessesPanel.tsx](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-web/src/components/ProcessesPanel.tsx)
- A diff-to-affected-things tool exists for AI agents. In the web page: not confirmed.
- `analyze --watch` re-reads on change.

**How it's built.** React, Sigma.js (WebGL), graphology, ForceAtlas2, Mermaid. Storage is LadybugDB. The browser hung on very large projects, so above 25,000 nodes or 50,000 arrows the page does not load the graph by itself. [ui-constants.ts](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-web/src/config/ui-constants.ts)

**Status and privacy.** Active. 49,292 stars. Licence is PolyForm Noncommercial, so not open source in the usual sense. Indexing is local. Chat uses the model you set up. [README](https://github.com/abhigyanpatwari/GitNexus)

**Opinions.** No useful thread found.

**Sources.** [graph.json](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-web/src/locales/en/graph.json) · [audit](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/docs/languages/receiver-resolution-audit.md) · [Rust gaps](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/docs/languages/rust-ingestion-gaps.md) · [ARCHITECTURE.md](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/ARCHITECTURE.md) · [constants.ts](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-web/src/lib/constants.ts) · [ProcessesPanel.tsx](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-web/src/components/ProcessesPanel.tsx) · [ui-constants.ts](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-web/src/config/ui-constants.ts) · [README](https://github.com/abhigyanpatwari/GitNexus)

## 7. CodeGraphContext

**What it shows.** A force-directed graph of files, classes and functions. Click for code, signature and a complexity number. You can hide arrow kinds. [visualization guide](https://github.com/CodeGraphContext/CodeGraphContext/blob/HEAD/docs/docs/guides/visualization.md)

**Where the graph comes from.** Tree-sitter by default. It can use compiler-backed SCIP indexes instead, for some languages. The docs say plainly that inferred links can be ambiguous and "dead code" only means "no caller found". [README](https://github.com/CodeGraphContext/CodeGraphContext)

**Members.** The database has `Property` and `Variable` kinds. [schema.py](https://github.com/CodeGraphContext/CodeGraphContext/blob/HEAD/src/codegraphcontext/tools/indexing/schema.py) Links from a field to its uses: not confirmed.

**Guided parts and change.** No tours found. `cgc watch` keeps it current. A graph can be exported as one file and opened elsewhere.

**How it's built.** Python and FastAPI, a React page. The website uses Sigma and react-force-graph. Many databases are supported.

**Status and privacy.** Active. MIT. 4,507 stars. Local. AI questions are optional and go to the provider you set.

**Opinions.** None found.

**Sources.** [visualization guide](https://github.com/CodeGraphContext/CodeGraphContext/blob/HEAD/docs/docs/guides/visualization.md) · [README](https://github.com/CodeGraphContext/CodeGraphContext) · [schema.py](https://github.com/CodeGraphContext/CodeGraphContext/blob/HEAD/src/codegraphcontext/tools/indexing/schema.py)

## 8. Graphify

**What it shows.** One clickable page, `graph.html`, with every thing as a dot, coloured by group. You can filter and search. [README](https://github.com/Graphify-Labs/graphify)

**Where the graph comes from.** Tree-sitter for code, no model. Each arrow is tagged `EXTRACTED` (written in the source) or `INFERRED` (worked out by the tool). A path between two things gets the tag of its weakest arrow. [README](https://github.com/Graphify-Labs/graphify)

**Members.** The README example shows methods. Fields: not confirmed.

**Guided parts and change.** Path between two things, and "explain". Tours: none found.

**How it's built.** Python. The drawing library was not confirmed.

**Status and privacy.** Active. Apache-2.0. About 165 thousand stars. Code is read locally. Documents and pictures go to a model.

**Opinions.** A C# relative launched as "compiler-accurate Find Usages". Our reading: that points at the weak spot of syntax-only graphs. [HN](https://news.ycombinator.com/item?id=49667188)

A close relative without a map: [codegraph](https://github.com/colbymchenry/codegraph), MIT, about 81 thousand stars. It re-reads one saved file in about 0.3 seconds on a 4,400-file project, says the maker. No visual side was seen in its README.

**Sources.** [README](https://github.com/Graphify-Labs/graphify) · [HN 49667188](https://news.ycombinator.com/item?id=49667188) · [codegraph](https://github.com/colbymchenry/codegraph)

## 9. CodeBoarding

**What it shows.** A handful of components at the top. You open one and see its parts, and so on. Free maps go three levels deep, paid ones ten. Clicking leads to source. [README](https://github.com/CodeBoarding/CodeBoarding) [pricing](https://codeboarding.org/pricing)

**Where the graph comes from.** The most careful split between code and model that was found.
- Real language servers give the call graph.
- The program decides the groups. The model may not move, merge or add any. It only gives names and one sentence each. [shared.py](https://github.com/CodeBoarding/CodeBoarding/blob/HEAD/agents/prompts/shared.py)
- Arrows between groups are counted from real calls, "no LLM needed". [cluster_relations.py](https://github.com/CodeBoarding/CodeBoarding/blob/HEAD/diagram_analysis/cluster_relations.py)
- The model may add an arrow static analysis cannot see (a queue, a plugin), but only with exact names on both sides as proof.

The makers say a model alone "often" invents structure that is not in the code. [HN](https://news.ycombinator.com/item?id=44737689)

**Members.** Arrow kinds are call, contains, inherits, names a type, and import. There is no "uses a field". [edge.py](https://github.com/CodeBoarding/CodeBoarding/blob/HEAD/static_analyzer/cfg/edge.py)

**Guided parts and change.** Change is the main selling point. Two versions are compared at the level of components: green is new, yellow is changed, dashed red is gone. It works for boxes and for arrows. It can run on every pull request. [getting started](https://codeboarding.org/getting-started)

**How it's built.** Python. Results go to one `analysis.json`. The web page is separate. Its drawing library was not confirmed.

**Status and privacy.** Active. Engine is MIT. 2,736 stars, 1,996 VS Code installs. Free, or $9.99 a month. Bits of code can go to the model you choose. Usage data is on by default and includes the project folder's name. [TELEMETRY.md](https://github.com/CodeBoarding/CodeBoarding/blob/HEAD/TELEMETRY.md)

**Opinions.** An early user wanted more about how classes use each other and how data moves. [HN](https://news.ycombinator.com/item?id=44051954)

**Sources.** [README](https://github.com/CodeBoarding/CodeBoarding) · [pricing](https://codeboarding.org/pricing) · [shared.py](https://github.com/CodeBoarding/CodeBoarding/blob/HEAD/agents/prompts/shared.py) · [cluster_relations.py](https://github.com/CodeBoarding/CodeBoarding/blob/HEAD/diagram_analysis/cluster_relations.py) · [HN 44737689](https://news.ycombinator.com/item?id=44737689) · [edge.py](https://github.com/CodeBoarding/CodeBoarding/blob/HEAD/static_analyzer/cfg/edge.py) · [getting started](https://codeboarding.org/getting-started) · [TELEMETRY.md](https://github.com/CodeBoarding/CodeBoarding/blob/HEAD/TELEMETRY.md) · [HN 44051954](https://news.ycombinator.com/item?id=44051954)

## 10. CodeViz

**What it shows.** Editable architecture diagrams inside VS Code (C4 and UML). You open a box to go one level down. You can ask for one flow. [site](https://www.codeviz.ai)

**Where the graph comes from.** This is the most useful story in the file. Version 1 used static analysis for about 15 languages. In December 2025 the founders wrote:
- "no one actually used CodeViz" to read code faster. People took screenshots for meetings.
- The graphs were "technically precise" but "way too noisy and didn't map to human abstractions".
- So version 2 lets a model read the code and draw, with links back to the source.

[HN](https://news.ycombinator.com/item?id=46112279)

**Members.** Not confirmed.

**Guided parts and change.** Pull requests can be drawn. Diagrams can be shared and exported to Mermaid, draw.io and PNG. Real-time editing is in the team plan. [pricing](https://www.codeviz.ai/pricing)

**How it's built.** React Flow, and an adapted gemini-cli. [HN](https://news.ycombinator.com/item?id=46112279)

**Status and privacy.** 90,273 installs. The extension was last updated 4 December 2025, so activity since then is not confirmed. Free tier: the price page says 5 diagrams a month, the launch post said 10. Then $19 a month, or $50 per person. Code goes to model providers. [Marketplace](https://marketplace.visualstudio.com/items?itemName=CodeViz.codeviz)

**Opinions.**
- A company had a serious incident after code was uploaded by an extension, and says such tools are a "no go". [HN](https://news.ycombinator.com/item?id=41398501)
- The maker of another diagram tool has never seen anyone use an auto-made dependency graph. [HN](https://news.ycombinator.com/item?id=41394000)
- A user asked what a line even means. The answer was: many different things. [HN](https://news.ycombinator.com/item?id=41394045)

**Sources.** [site](https://www.codeviz.ai) · [HN 46112279](https://news.ycombinator.com/item?id=46112279) · [pricing](https://www.codeviz.ai/pricing) · [Marketplace](https://marketplace.visualstudio.com/items?itemName=CodeViz.codeviz) · [HN 41398501](https://news.ycombinator.com/item?id=41398501) · [HN 41394000](https://news.ycombinator.com/item?id=41394000) · [HN 41394045](https://news.ycombinator.com/item?id=41394045)

## 11. Nogic

**What it shows.** A map of files, classes and functions inside VS Code. "Inspect" shows one node with its direct neighbours and hides the rest. You add more neighbours by hand. [Marketplace](https://marketplace.visualstudio.com/items?itemName=Nogic.nogic)

**Where the graph comes from.** Local indexing. The method is not stated. AI is optional and runs through a coding assistant you already have.

**Members.** Not confirmed.

**Guided parts and change.** The strongest set in this file for "what am I changing":
- **Current Diff Board:** a board that follows your unsaved-to-git work live, on save, stage and branch switch.
- **Diff Analyze:** groups your changes by purpose, each with a title, a short text and a picture. Uses AI.
- **Walkthroughs:** Space for next, P for back, Esc to leave. Changed blocks light up in step.
- **Boards:** named views with only the files, classes and functions you put there. Positions are saved.

**How it's built.** Closed. Not confirmed. [site](https://nogic.dev)

**Status and privacy.** Active, small. 12,245 installs, 7 ratings, free. Maker says code stays local and the static map needs no account.

**Opinions.** None found.

**Sources.** [Marketplace](https://marketplace.visualstudio.com/items?itemName=Nogic.nogic) · [site](https://nogic.dev)

## 12. GitDiagram

**What it shows.** One diagram per GitHub repository, with boxes that link to files and folders. No deeper levels. [README](https://github.com/ahmedkhaleel2004/gitdiagram)

**Where the graph comes from.** It began in 2024 as model only: file list plus README. Users found invented and missing arrows. It is now a mix, and the change is instructive:
- The program reads the code and makes a small numbered map of up to 46 files and folders.
- The model answers in those numbers, so a box cannot point to a wrong file.
- Each arrow is then checked against the code. A backed arrow cites the file. A backwards arrow is dropped. An unproven one is usually drawn dashed, at most four of them.
- About 28 arrows are drawn in total. At most two go into something that half the parts use.

[architecture.md](https://github.com/ahmedkhaleel2004/gitdiagram/blob/HEAD/docs/architecture.md)

**Members.** None.

**Guided parts and change.** New: a one-minute narrated video per repository. Diff view: none found.

**How it's built.** Next.js, Mermaid, ELK. Finished layouts are stored, so a second visit is instant.

**Status and privacy.** Active. MIT. 20,591 stars. Free. The code is fetched and read on their servers.

**Opinions.**
- One user checked the arrows by hand: one did not exist in the code, and a real one was missing. [HN](https://news.ycombinator.com/item?id=42524330) This was in 2024, before the checks.
- Another liked it because it does not draw every call, which is "almost always overwhelming". [HN](https://news.ycombinator.com/item?id=42526735)

**Sources.** [README](https://github.com/ahmedkhaleel2004/gitdiagram) · [architecture.md](https://github.com/ahmedkhaleel2004/gitdiagram/blob/HEAD/docs/architecture.md) · [HN 42524330](https://news.ycombinator.com/item?id=42524330) · [HN 42526735](https://news.ycombinator.com/item?id=42526735)

## 13. Swark

**What it shows.** One architecture diagram for a folder you pick. [README](https://github.com/swark-io/swark)

**Where the graph comes from.** Fully from a model, through GitHub Copilot. It sends as many files as fit and asks for a diagram. So files that do not fit are not in the picture.

**Members.** None.

**Guided parts and change.** None. Each run makes a new file.

**How it's built.** VS Code extension, Mermaid. It has a setting to repair broken Mermaid output.

**Status and privacy.** Quiet: last push March 2025. AGPL-3.0. 1,701 stars, 17,769 installs. Code goes to Copilot only. A log lists which files were used, which is a good habit.

**Opinions.** None found.

**Sources.** [README](https://github.com/swark-io/swark)

## 14. CodeSee, and GitKraken Codemaps

**What it shows.** CodeSee was an early web map of files and folders with arrows. The GitKraken page describes folders, file relations, and what is upstream and downstream. [GitKraken](https://gitkraken.com/solutions/codemaps)

**Where the graph comes from.** Not confirmed for either.

**Members.** Not confirmed.

**Guided parts and change.** GitKraken promises guided walkthroughs and discussions on the map. Not shipped, so not checked.

**How it's built.** Closed. Not confirmed.

**Status and privacy.**
- GitKraken bought CodeSee in May 2024. [blog](https://www.gitkraken.com/blog/gitkraken-launches-devex-platform-acquires-codesee)
- On 24 December 2026 the address codesee.io did not resolve when tried.
- GitKraken Codemaps still says "Coming Soon - Get Early Access", with no price. That is two and a half years after the purchase. [GitKraken](https://gitkraken.com/solutions/codemaps)

**Opinions.** Another project started in 2024 to fill the gap CodeSee left. [HN](https://news.ycombinator.com/item?id=42114034)

**Lesson (our reading).** Things you write on someone else's server can vanish with the company.

**Sources.** [GitKraken](https://gitkraken.com/solutions/codemaps) · [blog](https://www.gitkraken.com/blog/gitkraken-launches-devex-platform-acquires-codesee) · [HN 42114034](https://news.ycombinator.com/item?id=42114034)

## 15. Swimm

**What it shows.** Written documents and walkthroughs tied to code snippets. Not a map. [docs](https://docs.swimm.io)

**Where the graph comes from.** Its own static analysis, then a model for the text. Maker now claims "95%+ accurate". Not tested. [how it works](https://swimm.io/pricing)

**Members.** Not confirmed.

**Guided parts and change.** Auto-sync is the idea to know. Small code changes update the snippet by themselves. Bigger ones make a check fail, mark the document as possibly out of date, and tell you. [docs](https://docs.swimm.io/features/keep-docs-updated-with-auto-sync)

**How it's built.** Closed.

**Status and privacy.** The company has moved. The home page now sells the modernisation of old systems as a service. There is no public price. [home](https://swimm.io) Editor plugins are still in the docs.

**Opinions.** Not collected.

**Sources.** [docs](https://docs.swimm.io) · [how it works](https://swimm.io/pricing) · [docs](https://docs.swimm.io/features/keep-docs-updated-with-auto-sync) · [home](https://swimm.io)

## 16. Sourcegraph and SCIP

**What it shows.** Code pages where names can be clicked, plus hover, definition, references and implementations. Lists, not maps. [docs](https://sourcegraph.com/docs/code-navigation)

**Where the graph comes from.** Two clear levels:
- **Precise:** a compiler-grade index (SCIP), uploaded per commit. For Rust it is made by rust-analyzer. [docs](https://sourcegraph.com/docs/code-navigation/precise-code-navigation)
- **Search-based:** matches by name.

If several definitions fit, it shows them all and does not pick one. The docs also warn that an empty list "is not proof that a symbol is unused".

**Members.** The SCIP format is ready for fields. It has a `Field` kind, and marks for `ReadAccess` and `WriteAccess`. [scip.proto](https://github.com/scip-code/scip/blob/HEAD/scip.proto)

**Important for Strata, seen in the source:** rust-analyzer's SCIP output sets only the `Definition` mark. It never sets read or write. [scip.rs](https://github.com/rust-lang/rust-analyzer/blob/HEAD/crates/rust-analyzer/src/cli/scip.rs) But rust-analyzer does know the difference. Its reference search has `READ` and `WRITE`, and it sends them to editors in "document highlight" answers. [search.rs](https://github.com/rust-lang/rust-analyzer/blob/HEAD/crates/ide-db/src/search.rs) [to_proto.rs](https://github.com/rust-lang/rust-analyzer/blob/HEAD/crates/rust-analyzer/src/lsp/to_proto.rs) So "where is this field used" can come from the index Strata already reads. "Read or written" cannot.

**Guided parts and change.** An AI hover summary with sources, marked as possibly wrong. Tours on code: not confirmed.

**How it's built.** SCIP is an open Protobuf format. Apache-2.0, 958 stars.

**Status and privacy.** Active. Companies only, from $16,000 a year. Self-hosting is possible. [pricing](https://sourcegraph.com/pricing)

**Opinions.** Not collected.

**Sources.** [docs](https://sourcegraph.com/docs/code-navigation) · [docs](https://sourcegraph.com/docs/code-navigation/precise-code-navigation) · [scip.proto](https://github.com/scip-code/scip/blob/HEAD/scip.proto) · [scip.rs](https://github.com/rust-lang/rust-analyzer/blob/HEAD/crates/rust-analyzer/src/cli/scip.rs) · [search.rs](https://github.com/rust-lang/rust-analyzer/blob/HEAD/crates/ide-db/src/search.rs) · [to_proto.rs](https://github.com/rust-lang/rust-analyzer/blob/HEAD/crates/rust-analyzer/src/lsp/to_proto.rs) · [pricing](https://sourcegraph.com/pricing)

## 17. GitHub code navigation

**What it shows.** Clickable names in a file, and a symbols panel with definition and references. No map. [docs](https://docs.github.com/en/repositories/working-with-files/using-files/navigating-code-on-github)

**Where the graph comes from.** Tree-sitter, then a search for "entities with a given name". Our reading: two functions with the same name can be mixed up. Rust is supported. GitHub's more exact project, stack graphs, is archived. Its README says it is no longer supported. [stack-graphs](https://github.com/github/stack-graphs)

**Members.** Docs only speak of functions, classes and methods. Fields: not confirmed.

**Guided parts and change.** None on this feature.

**How it's built.** The parser is open source. The service is not.

**Status and privacy.** Active, free with GitHub, needs no setup. Works on code hosted there.

**Opinions.** Not collected.

**Lesson (our reading).** Even GitHub uses name matching, which needs no setup. Exact answers cost a build step.

**Sources.** [docs](https://docs.github.com/en/repositories/working-with-files/using-files/navigating-code-on-github) · [stack-graphs](https://github.com/github/stack-graphs)

## 18. Google Code Search and Kythe

**What it shows.** Source with every name linked. A panel lists uses. Beside each use, a small arrow opens who called that place, and so on upward. The call tree lives inside the list. [docs](https://developers.google.com/code-search/user/cross-references)

**Where the graph comes from.** Kythe, which records how the code is really compiled and then indexes that. So it needs a real build. Its README lists indexers for C++, Go and Java. [README](https://github.com/kythe/kythe)

**Members.** Kythe separates a plain use from a likely change: `ref/writes` means the place probably updates the value. It also has "influences", for one variable that affects another. [schema](https://kythe.io/docs/schema/)

**Guided parts and change.** None found. The index belongs to one version of the code. Clicking a link jumps to the version that was indexed, so links never point to shifted lines.

**How it's built.** Kythe is open source, Apache-2.0, 2,178 stars. Latest release v0.0.76, July 2026.

**Status and privacy.** Kythe still gets releases. Code Search has these links only for some projects and languages. [docs](https://developers.google.com/code-search/user/cross-references)

**Opinions.** Not collected.

**Sources.** [docs](https://developers.google.com/code-search/user/cross-references) · [README](https://github.com/kythe/kythe) · [schema](https://kythe.io/docs/schema/)

## 19. IcePanel

**What it shows.** Hand-made architecture diagrams at the C4 levels: system, app, component. You open a box to go down. [docs](https://docs.icepanel.io)

**Where the graph comes from.** People draw it, or import a file. It does not read your code by itself, as far as the docs show.

**Members.** None. It stops above code.

**Guided parts and change.**
- **Flows** are the richest story format found. A flow plays over an existing diagram, step by step. There are 8 step kinds. Among them: intro, message, work inside one box, either/or, at the same time, jump to another flow, and plain information. A jump can return to where you were. [flows](https://docs.icepanel.io/visual-storytelling/flows.md)
- **Tags** recolour the same diagram by risk, cost, version and so on. [tags](https://docs.icepanel.io/visual-storytelling/perspective-tags.md)
- **Drafts** show a future version without touching the current one. [drafts](https://docs.icepanel.io/future-state-design/drafts.md)
- **Versions** are snapshots on a timeline. [versions](https://docs.icepanel.io/future-state-design/versioning.md)
- The flow list shows how often each flow was viewed.

**How it's built.** Closed. Not confirmed.

**Status and privacy.** Active. Free for 1 editor and 100 objects, then $40 or $80 per editor per month. Diagrams are stored on their servers. [pricing](https://icepanel.io/pricing)

**Opinions.**
- "Nobody on my team ... will spend the time to keep these updated." [HN](https://news.ycombinator.com/item?id=34350943)
- One long-time tester is "completely overwhelmed by the UI" every time. [HN](https://news.ycombinator.com/item?id=34339837)
- Scroll should zoom and the middle button should pan. [HN](https://news.ycombinator.com/item?id=34340498)

**Sources.** [docs](https://docs.icepanel.io) · [flows](https://docs.icepanel.io/visual-storytelling/flows.md) · [tags](https://docs.icepanel.io/visual-storytelling/perspective-tags.md) · [drafts](https://docs.icepanel.io/future-state-design/drafts.md) · [versions](https://docs.icepanel.io/future-state-design/versioning.md) · [pricing](https://icepanel.io/pricing) · [HN 34350943](https://news.ycombinator.com/item?id=34350943) · [HN 34339837](https://news.ycombinator.com/item?id=34339837) · [HN 34340498](https://news.ycombinator.com/item?id=34340498)

## 20. Structurizr

**What it shows.** C4 diagrams made from one text file. One model, many views. [docs](https://docs.structurizr.com)

**Where the graph comes from.** You write it. Parts can be pulled from code with its library, but the diagram is mainly hand-kept.

**Members.** Not shown as such.

**Guided parts and change.** An animation button adds parts in steps. A perspective button (security, performance) lights up the matching parts. The server version keeps old versions and branches. [viewer](https://docs.structurizr.com/server/diagrams/viewer) [perspectives](https://docs.structurizr.com/server/diagrams/perspectives)

**How it's built.** Java. Layout by Dagre, which the docs say "isn't perfect and may fail on diagrams that include lots of nested elements". You can then drag boxes by hand. [editor](https://docs.structurizr.com/server/diagrams/editor)

**Status and privacy.** Active, latest release 19 September 2026. Apache-2.0, 630 stars on the new combined repository. The `local` command is free and only answers on your own computer. The server needs a paid licence. [local](https://docs.structurizr.com/local)

**Opinions.** Not collected.

**Sources.** [docs](https://docs.structurizr.com) · [viewer](https://docs.structurizr.com/server/diagrams/viewer) · [perspectives](https://docs.structurizr.com/server/diagrams/perspectives) · [editor](https://docs.structurizr.com/server/diagrams/editor) · [local](https://docs.structurizr.com/local)

## 21. Ilograph

**What it shows.** Nested boxes you open to see more. Selecting a box hides everything unrelated. The same things can be seen from several "perspectives". Small dots on a box say in which other perspectives it also appears, and a click takes you there with the box still selected. [browsing](https://www.ilograph.com/docs/getting-started/browsing-diagrams/)

**Where the graph comes from.** You write a text file. No code reading.

**Members.** None.

**Guided parts and change.**
- **Detail slider** in the corner: less or more detail for the whole picture. One user missed it completely and had asked for that very thing. [HN](https://news.ycombinator.com/item?id=22008845)
- **Walkthroughs** are a list of slides. A slide has text plus what to select, open, light up and hide, and how much detail. Anything you leave out stays as it was on the slide before. [walkthroughs](https://www.ilograph.com/docs/editing/walkthroughs/)
- **Sequences** can contain smaller sequences you zoom into. [spec](https://www.ilograph.com/docs/spec/)

**How it's built.** Closed. Not confirmed.

**Status and privacy.** Active. Free plan, then $18 a month (paid yearly) or $22. Team is $25 or $30 per editor. A desktop version and single-file HTML export exist. [pricing](https://www.ilograph.com/pricing.html)

**Opinions.**
- The walkthrough was "extremely well put together" and avoids too much at once. [HN](https://news.ycombinator.com/item?id=22002474)
- Show only the top level at first, or it "gets cluttered fast". [HN](https://news.ycombinator.com/item?id=22003352)

**Sources.** [browsing](https://www.ilograph.com/docs/getting-started/browsing-diagrams/) · [HN 22008845](https://news.ycombinator.com/item?id=22008845) · [walkthroughs](https://www.ilograph.com/docs/editing/walkthroughs/) · [spec](https://www.ilograph.com/docs/spec/) · [pricing](https://www.ilograph.com/pricing.html) · [HN 22002474](https://news.ycombinator.com/item?id=22002474) · [HN 22003352](https://news.ycombinator.com/item?id=22003352)

## 22. LikeC4

**What it shows.** Architecture diagrams from text files, any number of nested levels. You drill down, open the details of one relation, and jump between views. [docs](https://likec4.dev)

**Where the graph comes from.** You write it in its own small language. The site says "generated from your code", which means that language, not your program. A relation can link to exact source lines. [relationships](https://likec4.dev/dsl/relationships/)

**Members.** None by default.

**Guided parts and change.**
- **Dynamic views:** a list of steps, shown as a diagram or as a sequence, with a note per step. A step can lead to a more detailed view. [dynamic views](https://likec4.dev/dsl/views/dynamic/)
- **Walkthrough:** arrow keys move, Esc leaves. It remembers the camera position before the start and goes back to it at the end. [source](https://github.com/likec4/likec4/blob/HEAD/packages/diagram/src/likec4diagram/state/machine.state.ready.walkthrough.ts)
- **Model diffs:** a named change set you can look at before applying it. The link opens that diff. If the model moved on since, you get an error. [diffs](https://likec4.dev/dsl/diff/)
- **Layout drift:** if you moved boxes by hand and the model changed, it tells you and lets you compare. [source folder](https://github.com/likec4/likec4/tree/HEAD/packages/diagram/src/navigationpanel/comparepanel)
- Live reload while you edit.

**How it's built.** TypeScript, React Flow for drawing, Graphviz for layout, XState for modes, d3-force for a loose graph mode. [layout docs](https://likec4.dev/dsl/views/layout/) [package.json](https://github.com/likec4/likec4/blob/HEAD/packages/diagram/package.json)

**Status and privacy.** Very active. MIT. 6,634 stars. About 332 thousand npm downloads in a week. Local.

**Opinions.** None found worth citing.

**Sources.** [docs](https://likec4.dev) · [relationships](https://likec4.dev/dsl/relationships/) · [dynamic views](https://likec4.dev/dsl/views/dynamic/) · [source](https://github.com/likec4/likec4/blob/HEAD/packages/diagram/src/likec4diagram/state/machine.state.ready.walkthrough.ts) · [diffs](https://likec4.dev/dsl/diff/) · [source folder](https://github.com/likec4/likec4/tree/HEAD/packages/diagram/src/navigationpanel/comparepanel) · [layout docs](https://likec4.dev/dsl/views/layout/) · [package.json](https://github.com/likec4/likec4/blob/HEAD/packages/diagram/package.json)

## 23. Nx project graph

**What it shows.** Projects in a monorepo and who depends on whom. Not files or functions. [docs](https://nx.dev/docs/features/explore-graph)

**Where the graph comes from.** Source code, installed packages and TypeScript settings, so you rarely write a dependency by hand. Results are cached and only changed files are read again. [docs](https://nx.dev/docs/features/explore-graph)

**Members.** None.

**Guided parts and change.** The docs say the full graph "can be unmanageable even for smaller repositories". Their answers:
- Start from one project and set how many steps around it to show.
- Folder boxes that open in place, or that you can enter.
- Click an arrow to see which files cause it.
- Pick a start and an end to see the chain between them.
- Show only what your change affects.

**How it's built.** Cytoscape with dagre are in its package list. [package.json](https://github.com/nrwl/nx/blob/HEAD/package.json)

**Status and privacy.** Very active. MIT. 29,534 stars. Local.

**Opinions.** Useful for finding cycles, otherwise little you can't see in the folders. [HN](https://news.ycombinator.com/item?id=47978787)

**Sources.** [docs](https://nx.dev/docs/features/explore-graph) · [package.json](https://github.com/nrwl/nx/blob/HEAD/package.json) · [HN 47978787](https://news.ycombinator.com/item?id=47978787)

## 24. dependency-cruiser and Madge

**What it shows.** JavaScript and TypeScript files, and who imports whom. As a picture, or as text. [dependency-cruiser](https://github.com/sverweij/dependency-cruiser) [Madge](https://github.com/pahen/madge)

**Where the graph comes from.** Import statements. Reliable for what it covers. It says nothing about calls or types.

**Members.** None.

**Guided parts and change.**
- dependency-cruiser checks **rules** you write, such as "no cycles" or "this folder may not use that one". It can accept today's violations and only report new ones.
- `--focus` shows one thing and its neighbours. `--reaches` shows everything that depends on it. `--affected` shows what changed since a git version, plus everything that reaches it. `--collapse` folds to folder level. [cli.md](https://github.com/sverweij/dependency-cruiser/blob/HEAD/doc/cli.md)
- Madge colours cycles red and can list only the cycles.

**How it's built.** JavaScript, pictures by Graphviz.

**Status and privacy.** Both MIT and local. dependency-cruiser: active, 7,570 stars, 12.0 million npm downloads in a week. Madge: last push January 2026, 10,198 stars, 3.6 million downloads. Both also do checks in builds without any picture, so downloads do not mean people look at the pictures.

**Opinions.** Not collected.

**Sources.** [dependency-cruiser](https://github.com/sverweij/dependency-cruiser) · [Madge](https://github.com/pahen/madge) · [cli.md](https://github.com/sverweij/dependency-cruiser/blob/HEAD/doc/cli.md)

## 25. emerge

**What it shows.** A force-directed graph of files or classes in one web page, coloured by group, with heat colours for size and change. [README](https://github.com/glato/emerge)

**Where the graph comes from.** Its own simple parsers. No Rust in the list.

**Members.** None. It counts methods.

**Guided parts and change.** Git numbers: how often files change, and which change together. Tours: none.

**How it's built.** Python, D3 on a canvas, Louvain grouping. It does extra work to keep colours the same between runs.

**Status and privacy.** Slow but alive: last push August 2026. MIT. 1,209 stars. Local.

**Opinions.** None found.

**Sources.** [README](https://github.com/glato/emerge)

---

## Comparison table

"Exact" means compiler or language-server quality. "Syntax" means tree-sitter or similar. "Model" means a language model draws the arrows.

| Tool | Levels | Arrows from | Fields | Tours | Shows change | Code stays local | Licence or price |
|---|---|---|---|---|---|---|---|
| **Strata** (ours) | folder, file, type, function, code | exact (rust-analyzer SCIP) | **yes, with every use** | no | changed lines glow | yes | - |
| Codemaps | one question at a time | model | not confirmed | text per group | snapshot only | no | closed |
| DeepWiki | wiki pages | model | not confirmed | no | not confirmed | no | free for public code |
| Google Code Wiki | wiki pages | model | not confirmed | no | rewritten on change | no | preview |
| Understand Anything | layer, folder, file, code | syntax, model for text | found but not shown | **yes** | changed and affected | only with a local model | MIT, cloud from $5 |
| CBM Lens | folder, file, symbol, code | syntax plus own types | node exists, view not confirmed | no | not confirmed on map | yes | MIT |
| GitNexus | one graph, depth filter | syntax plus own types | in data, uses not in UI filter | ready-made flows | for agents | yes, chat optional | non-commercial |
| CodeGraphContext | one graph | syntax, SCIP optional | node exists | no | live re-read | yes | MIT |
| Graphify | one graph | syntax, tagged | not confirmed | no | not confirmed | yes for code | Apache-2.0 |
| CodeBoarding | up to 10 nested levels | exact (language servers) | no | no | **best: added, changed, gone** | model sees parts | MIT, $9.99 |
| CodeViz | C4 levels | model | not confirmed | no | pull requests | no | from $19 |
| Nogic | file, class, function | local, method unknown | not confirmed | **yes, AI** | **live diff board** | yes, says maker | free, closed |
| GitDiagram | one | model, checked by code | no | video | no | no | MIT |
| Swark | one | model | no | no | no | goes to Copilot | AGPL-3.0 |
| GitKraken Codemaps | folder, file | not confirmed | not confirmed | promised | not confirmed | not confirmed | not out yet |
| Swimm | documents | own analysis, model | not confirmed | written | **marks stale docs** | not confirmed | no public price |
| Sourcegraph | code and lists | exact or by name | in the format | no | per commit | self-host possible | from $16,000 a year |
| GitHub | code and lists | by name | not confirmed | no | no | hosted | with GitHub |
| Kythe / Code Search | code and lists | exact | **reads and writes apart** | no | per version | Kythe yes | Apache-2.0 |
| IcePanel | C4 levels | by hand | no | **flows** | drafts, versions | no | from $40 |
| Structurizr | C4 levels | by hand | no | animation | versions on server | yes with `local` | Apache-2.0 |
| Ilograph | nested, detail slider | by hand | no | **slides** | history | desktop version | from $18 |
| LikeC4 | any nesting | by hand | no | **steps** | model diffs | yes | MIT |
| Nx | project | source and settings | no | no | affected | yes | MIT |
| dependency-cruiser, Madge | file, folder | imports | no | no | affected (first one) | yes | MIT |
| emerge | file, class | syntax | no | no | git heat colours | yes | MIT |

---

## Ideas worth taking

Ordered by how well they fit Strata: local, no AI, exact arrows, hand-written notes.

**Members (the next step)**

1. **Give a field its own node and its own list of uses, apart from functions.** From GitNexus, which keeps `HAS_PROPERTY` and `HAS_METHOD` separate. It does not seem to show uses on its map. That gap is open to us.
2. **Split uses into "read" and "written".** From Kythe (`ref/writes`) and the SCIP format. rust-analyzer's SCIP output leaves this out (section 16). Two possible ways: ask rust-analyzer as a language server for highlights, or work out the simple cases from syntax (`x.field = ...`, `&mut x.field`). Neither was tried. Any guess from syntax should be marked as a guess.
3. **Open callers inside the list.** From Google Code Search. Next to each use, a small arrow shows who calls that place. You go up the chain without leaving the panel.

**Finding your way**

4. **One thick arrow with a number between two boxes.** Opening a box splits it. Nothing moves. From Understand Anything.
5. **Click an arrow to see what causes it.** From Nx and LikeC4. "These 6 lines make this arrow."
6. **From here to there.** Pick two things, see the call path with the source lines. From CBM Lens, Nx and Graphify. Follow arrow direction, unlike Understand Anything.
7. **Only the neighbours.** Hide everything except one thing and its direct links, then add more by hand. From Nogic, Ilograph and dependency-cruiser.
8. **A detail slider,** if zoom alone is not enough. From Ilograph. Make it easy to notice.
9. **Limit arrows into things everybody uses.** From GitDiagram, at most two. A color helper should not pull 40 lines across the map.

**Stories**

10. **Tours as a small text file, next to the notes.** Each step has a sentence, what to fly to, and what to light up. Anything left out stays as before. From Ilograph's slides. It fits the existing hand-written notes, needs no AI, and lives in git.
11. **Good manners for tours.** Arrow keys, a step counter, Esc to leave, and the camera returns to where you were. From LikeC4 and Nogic.
12. **A step can jump into another tour and come back.** From IcePanel.
13. **A starter tour made by plain rules.** Start at what nobody calls, then follow dependencies. From Understand Anything's version without AI. You then edit the sentences.
14. **Warn when a tour or note no longer fits the code.** From Swimm. Strata already warns about notes for things that are gone. The next step is to warn when the code under a note changed a lot.
15. **A link to exactly this view.** From CBM Lens and LikeC4: position and selection in the address. Also gives a working Back button.

**Change**

16. **Changed and affected in two colours, with counts.** From Understand Anything and dependency-cruiser.
17. **Compare two versions at folder level.** Green for new, yellow for changed, dashed red for gone, also for arrows. From CodeBoarding. "This change made A depend on B" is worth more than glowing lines.
18. **A board with only what you are changing now.** From Nogic. It follows each save.

**Trust**

19. **Say what is missing.** From CBM Lens and Sourcegraph. Show files that could not be read. Write "no uses found", not "unused".
20. **Rules for arrows.** From dependency-cruiser. One line such as "utils may not use app", and the map draws a broken rule in red. Accept old cases, report new ones.
21. **Let a person name the pages that matter.** From DeepWiki's steering file. It confirms that hand-written notes are the right base.

## Mistakes to avoid

1. **Drawing everything at once.** The most repeated complaint, for every graph here. CodeViz dropped its exact graph because it was too noisy. Exact is not enough. Choosing what to show is the work.
2. **A pretty picture without a job.** CodeViz found that people only took screenshots. Strata should answer daily questions: who changes this field, what breaks if I touch this, what did I just change.
3. **Letting a model draw arrows.** Users who checked by hand reported wrong or missing parts in GitDiagram (2024) and DeepWiki. CodeBoarding takes its arrows from code analysis. GitDiagram now checks the model's arrows against the code.
4. **Matching by name.** It ties a call to an unrelated function with the same name. See the open Rust reports for CBM. Strata uses rust-analyzer. Keep it that way, even though it is slower.
5. **Finding fields and not showing them.** Understand Anything does this today.
6. **One free-floating force layout.** Our reading: if boxes land somewhere else each time, you can't remember where things are. Keep fixed places.
7. **One long row of boxes.** Understand Anything had to replace its layout because of this. Dagre also has trouble with nested boxes, says Structurizr.
8. **Laying out again when only the highlight changed.** Keep position and colour as separate work.
9. **Lines without a clear meaning.** In CodeViz one line could mean many things. Each arrow should have one kind, shown on hover.
10. **Movement that looks like real execution.** The code path is only possible, not recorded. CBM Lens says so in its text. "Show everything it sets off" should say "could set off".
11. **Maps that go stale in silence.** The main doubt about Codemaps. Strata re-reads on save. It should still show when the map is older than the code, for example while rust-analyzer is running.
12. **Diagrams kept by hand.** IcePanel users say nobody updates them. Keep the hand-written part to one sentence per folder and a few tours.
13. **Tours and notes on someone else's server.** CodeSee's site is gone. Plain files in the project survive.
14. **Losing the reader's trust over privacy.** Several people in the CodeViz thread refuse tools that upload code. Local-only is a real advantage. Say it early.

---

## Could not be confirmed

- No tool was run. Speed, looks and accuracy come from the makers' pages, source files and user comments.
- How any tool draws a field on screen. This was only checked in source for Understand Anything and GitNexus.
- What CodeSee's maps could do in detail. Its site is gone and an old article about it refused to load.
- Whether Google Code Wiki works on private code today.
- How closed tools are built: Codemaps, DeepWiki, Code Wiki, Nogic, IcePanel, Ilograph.
- Whether CodeViz is still being updated after December 2025.
- Real use, as opposed to stars. Star counts of the 2026 tools are very high for their age.
