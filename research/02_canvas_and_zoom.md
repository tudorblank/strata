# Code on a canvas, and maps you can zoom

Tools that put code on a big 2D (or 3D) surface: zoomable maps, canvas editors, code cities.

**How to read this**

- Everything was looked up on 24 December 2026. Star counts are from that day unless a line says otherwise.
- "Maker says" means a claim from the tool's own page. It was not tested. No tool was installed or run.
- "Seen in the source" means the public source file was read. File paths are inside the linked repository.
- "Opinion" means one person's comment. It is not a fact about the tool.
- "Not confirmed" means no reliable source was found. "Not found" means it was looked for and not seen, which is not proof that it's missing.
- "Our reading" marks a conclusion drawn here.

**The short version**

1. Two tools are very close to Strata: **CodeScape** (1) and **blockviz** (2). Both are open source, both read Rust, both zoom from the whole project down to code.
2. Free canvases, where you arrange the windows yourself, keep failing for the same reason: arranging is work. Automatic maps don't have that problem.
3. The good maps open a box when its contents become readable on screen, not at a fixed zoom number. One uses two limits, so a box doesn't flicker between open and closed.
4. The good maps don't draw all arrows at full strength. They draw them faint, or only for what you point at, or only the suspicious ones.
5. Things must stay where they were. Packing layouts and force layouts both move old boxes when something new arrives. Strata packs in columns, so this matters here.
6. In the tools whose source was read, none was found that lists every use of one field. Strata does.

---

## 1. CodeScape

The closest match to Strata.

**What it shows.** A whole codebase as one zoomable map, plus a review of what changed. It reads Java, Go, TypeScript/JavaScript and Rust. [repo](https://github.com/bytewise-solutions/codescape) From far to near: modules, packages, types, methods, then the source. [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)

**Zoom and layout.**
- Limits are in pixels on screen, seen in `crates/codescape/src/canvas.rs`: a box opens at 220 px wide, arrows inside it appear when its children average 36 px, a type gives way to its whole file at 600 px, and nothing under 3 px is drawn. [repo](https://github.com/bytewise-solutions/codescape)
- When a file is open, the code fills the map area. Zooming then only changes the text size. Esc goes back. [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)
- The layout is automatic and in layers: entry points on top, what they depend on below. Each container is laid out by itself, only when needed. Seen in `crates/codescape-layout`.
- Children that hold an entry point stay on the top row in alphabetical order, "so a project looks the same from one day to the next". Hiding a kind of arrow never moves a box. [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)
- Moving boxes by hand: not found.

**Less clutter.** Data types and helpers hide behind "+ N details". Tests, errors and loggers are hidden by default. The panel says why something is hidden and offers "Always show". [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)

**Arrows.** All from the [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md):
- "Quiet arrows": all are drawn, but faint. Pointing at a box lights up its own.
- Select a box: what it uses is pink, what uses it is blue, the rest dims.
- Arrows that go up against the layers are red.
- Click an arrow to get the list of calls behind it, each with its line.
- Arrows join cards, not single methods.

**Members.**
- A type is a card: name, then fields, then methods, with a gap between fields and methods. At most 8 fields and 14 methods, then "+N more". Seen in `crates/codescape-layout/src/size.rs`.
- Methods from every `impl` block land on their type. Signs show visibility. A dot marks methods used from outside. Switches hide private members, fields, getters and constructors. [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)
- A field is stored with its name, type, visibility and line. A list of where it's used was not found. Seen in `crates/codescape-format/src/file.rs`.
- Enum variants in Rust: the parser reads struct and tuple fields, and skips the body of an enum. Seen in `crates/codescape-rust/src/parse.rs`. So variants do not reach the card as fields.

**Edit, follow, save, share.** No editing found. Jump with Ctrl+K, back with Alt+Left, breadcrumbs, minimap, a sequence diagram of any method. Settings can be shared in `codescape.toml`. A screenshot can be made from the command line. [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)

**Unused code.** Marks what nothing calls or names, apart from what only tests use. The guide says to read it as a hint. [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)

**Going up.** The sequence diagram can climb the callers to where it starts ("Whole chain"). [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)

**Review.** Red marks show where lines were removed, hover to read them. Compare two versions: new is green, changed is amber, the rest dims. The list of changes is sorted by risk. You tick what you've read, and the tick goes away if that text changes again. [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)

**How it's built.** Rust, egui drawn with wgpu, tree-sitter, an index file mapped into memory. Maker says: about one million made-up lines indexed in 1.4 s, and 0.65 ms at worst to build a frame while zooming. [benchmarks](https://github.com/bytewise-solutions/codescape/blob/master/docs/benchmarks.md) Maker also says about 60–80 % of calls are resolved for Java, Go and Rust, and nothing inside Rust macros is read. [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md)

**Status.** Alive and very new. MIT. [v0.3.0](https://github.com/bytewise-solutions/codescape/releases/tag/v0.3.0), last commit 20 October 2026, 0 stars in GitHub search.

**Opinions.** None found.

**Sources.** [repo](https://github.com/bytewise-solutions/codescape) · [user guide](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md) · [benchmarks](https://github.com/bytewise-solutions/codescape/blob/master/docs/benchmarks.md)

---

## 2. blockviz

**What it shows.** Nested block diagrams. Repository → file → class → function. Inside a function you see how values flow, not the text. Zoom into a call and you are inside the called function. Python, JavaScript/TypeScript, Rust and Go. [repo](https://github.com/BlueBlazin/blockviz) · [demo](https://blueblazin.github.io/blockviz/)

**Zoom and layout.**
- Boxes "open smoothly as their interior becomes large enough". Text needs at least 7 px. Opening starts at one inner scale and ends at a larger one, so it's a slide and not a jump. Seen in `src/canvas/renderer.ts` (`OPEN_FROM`, `OPEN_TO`, `LEGIBLE`). [repo](https://github.com/BlueBlazin/blockviz)
- A called function is shown again inside every caller, by pointing to the same drawing. So one definition can appear in many places. [repo](https://github.com/BlueBlazin/blockviz)
- The layout is automatic, in layers, from the inside out. It's computed once, in Rust. How much it moves after a code change: not confirmed.

**Arrows.** Right-angled lines with their own tracks. "Tidy arrows" makes all lines from one block share a trunk. Between files, an arrow is left out when a longer path already says the same thing. Click an arrow to follow that value through the function. Seen in `FEATURES.md`. [repo](https://github.com/BlueBlazin/blockviz)

**Members.**
- A struct or enum is drawn with the methods of its `impl` blocks. Enum variants are listed. Seen in `crates/blockviz-core/src/rust/lower.rs`.
- Fields whose type belongs to the project are "components". Fields with standard types are "state". Wrappers are looked through: `Arc<Mutex<Db>>` counts as `Db`. [repo](https://github.com/BlueBlazin/blockviz)
- "Used by" lists every place a definition is used: who calls a function, who builds a type or has one inside. Single fields are not named there. [repo](https://github.com/BlueBlazin/blockviz)
- A list of where one field is used: not found.

**Edit, follow, save, share.** No editing found. The address in the browser names what you're looking at, and Back works. Click a line of code to select its block, and the other way round. A pull request view colors what changed and fades the rest. [repo](https://github.com/BlueBlazin/blockviz)

**How it's built.** A Rust core compiled to WebAssembly, running in a worker. The page only draws, on a plain 2D canvas, and only when something changed. Rust is read with `syn`. Maker says: ripgrep (about 56,000 lines) takes under half a second natively, and the Python standard library (about 330,000 lines) is heavy in the browser. Maker says macros are not expanded. [repo](https://github.com/BlueBlazin/blockviz)

**Status.** Alive. MIT. Last commit 17 October 2026. 75 stars, according to [a survey from 2 November 2026](https://github.com/lmerynda/zoom-in-architecture/blob/main/docs/research/2026-11-02-landscape.md).

**Opinions.** None found.

**Sources.** [repo](https://github.com/BlueBlazin/blockviz) · [demo](https://blueblazin.github.io/blockviz/)

---

## 3. Zoom-in architecture

A prototype, but it wrote down what it learned. Those notes are worth more than the tool.

**What it shows.** One map from the whole system down to a file and its code. A pattern scanner finds which file uses which. An AI agent groups files into parts and must give `file:line` as proof. [repo](https://github.com/lmerynda/zoom-in-architecture)

**Zoom and layout.** From the maker's [findings](https://github.com/lmerynda/zoom-in-architecture/blob/main/docs/research/2026-11-02-spike-findings.md):
- "Open on legibility (child card width), not at fixed zoom levels."
- Children show as faint previews from 1.5 px. Their names appear as a card grows from 70 to 120 px.
- "Positions never change while zooming."
- Packing filled 87 % of a card, layers only 54–79 %.
- Whether the map stays put when the code changes was not tested.
- "Folders are the wrong source for structure." They show where files are stored. (Maker's view.)

**Arrows.** Same [findings](https://github.com/lmerynda/zoom-in-architecture/blob/main/docs/research/2026-11-02-spike-findings.md):
- Right-angled, through the gaps between cards. "No edge ever crosses a card." Lines merge into shared trunks.
- Pointing: leaving is amber, entering is cyan. Clicking fades everything unrelated.
- When an arrow leaves the screen, a small label at the edge says where it goes: "Stripe ×2 →".

**A test of force layout.** 257 files and 978 links became "a hairball". With 10 to 40 boxes it was useful. "A force layout moves when the code changes." [experiment](https://github.com/lmerynda/zoom-in-architecture/blob/main/docs/research/2026-11-10-force-layout-experiment.md)

**Problems it found in itself.** Clicking a shared trunk opened a different arrow than the label named. The selection color wiped out the color that says what kind of arrow it is. Closed cards inside an open one were nearly invisible. [review](https://github.com/lmerynda/zoom-in-architecture/blob/main/docs/research/2026-11-24-ux-council.md)

**Members.** Not confirmed. It works with files, not fields.

**How it's built.** ELK for packing, in web workers. PixiJS for drawing. Maker says: 10,000 boxes laid out and routed in 617 ms. [findings](https://github.com/lmerynda/zoom-in-architecture/blob/main/docs/research/2026-11-02-spike-findings.md)

**Status.** Alive. MIT. Last commit 20 December 2026, 0 stars in GitHub search.

**Opinions.** None found.

**Sources.** Linked above.

---

## 4. Codebase Atlas

Almost the same name. Not related.

**What it shows.** Three levels: modules, files, symbols. TypeScript/JavaScript, Swift, Objective-C, Kotlin, Java. No Rust. [repo](https://github.com/imsoso/codebase-atlas)

**Zoom and layout.** Fixed zoom numbers, but two for each switch: files appear at 1.98 and go away at 1.62, symbols appear at 4.4 and go away at 3.6. So a small wobble of the wheel changes nothing. At most 180 boxes per view. Seen in `packages/map-view/src/index.ts`. Layers by ELK. [repo](https://github.com/imsoso/codebase-atlas)

**Arrows.** Every arrow links to a file and a range of lines. A panel follows relations over several steps. [repo](https://github.com/imsoso/codebase-atlas)

**Members.** "Symbols" is the lowest level. Fields apart from functions: not confirmed.

**Other.** Colors for what changed between two git versions, search, and a 15-second guided tour. [repo](https://github.com/imsoso/codebase-atlas)

**How it's built.** TypeScript, PixiJS, React, tree-sitter. Maker says: 1,147 files and 53,991 symbols, first picture after about 2.4 s, first full read about 6 s. [repo](https://github.com/imsoso/codebase-atlas)

**Status.** Alive. MIT. Last commit 5 December 2026, 2 stars.

**Opinions.** None found.

**Sources.** [repo](https://github.com/imsoso/codebase-atlas)

---

## 5. code-map (Makepad)

**What it shows.** Every file as a box, sized by its number of lines, grouped by folder. Zoom in and the real text appears. [repo](https://github.com/Peeter95/code-map)

**Zoom and layout.**
- A treemap (squarified). Seen in `src/model.rs`.
- Three looks, by the height of one line on screen: under 0.6 px a tinted box, from 0.6 to 9 px one colored strip per line, from 9 px real text. Seen in `src/map_view.rs`.
- Limits per frame: 400,000 rectangles and 500 labels. Text is loaded only when needed. Same file.

**Arrows.** None found.

**Members.** None. Files and lines only.

**Other.** A heat view for "recently changed" and "changed most". It colors by rank, so one very busy file doesn't make all others look cold. Search fades what doesn't match. There's a 3D city view. [repo](https://github.com/Peeter95/code-map)

**How it's built.** Rust and Makepad, drawn by the graphics card. Maker says it was tested on macOS only. [repo](https://github.com/Peeter95/code-map)

**Status.** Last commit 17 September 2026, 119 stars. Licence: not confirmed. None is named in the README or `Cargo.toml`.

**Opinions.** None collected. A related Makepad demo got press for showing 2.5 million lines at over 120 frames per second while using 21 GB of memory. Only the headline could be read. [Tom's Hardware](https://www.tomshardware.com/tech-industry/developer-builds-viral-3d-source-code-visualizer-that-consumes-21gb-of-ram-flies-around-2-5-million-lines-of-code-at-over-120-frames-per-second)

**Sources.** [repo](https://github.com/Peeter95/code-map)

---

## 6. Code Bubbles, and Patchworks as the counter-test

**What it shows.** Not the whole codebase. Only what you opened. Each piece is a "bubble": an editable view of a fragment "such as a method or collection of member variables". So the fields of a class get their own bubble. [CHI 2010 paper](https://cs.brown.edu/people/spr/codebubbles/CHI-final.pdf)

**Zoom and layout.**
- A wide surface you pan over, mostly left and right, with an overview bar on top. Zoom is a small extra. [CHI 2010 paper](https://cs.brown.edu/people/spr/codebubbles/CHI-final.pdf)
- Bubbles never overlap. A new one pushes the others away as little as possible. [ICSE 2010 paper](https://cs.brown.edu/people/spr/codebubbles/icsefinal.pdf)
- Put bubbles side by side and they become a group. Groups can be saved, opened again and shared. Same papers.

**Arrows.** Only between things you opened: from the line with the call to the definition. Right-angled, "similar to electrical circuit diagrams". Pointing at a bubble lights the whole chain that leads to it. [CHI 2010 paper](https://cs.brown.edu/people/spr/codebubbles/CHI-final.pdf)

**Measured.** 20 students, compared with Eclipse: the tasks took 33.2 % less time, with 50.5 % fewer repeated jumps. [CHI 2010 paper](https://cs.brown.edu/people/spr/codebubbles/CHI-final.pdf)

**The counter-test.** Patchworks uses a fixed grid, three wide, on a ribbon. 15 students compared all three. Patchworks and Code Bubbles were both faster than Eclipse. Patchworks had less than half the wrong jumps of either. Code Bubbles users spent over 8 minutes more on opening and arranging than Patchworks users. [CHI 2014 paper](https://austinhenley.com/pubs/Henley2014CHI_Patchworks.pdf) Its author later wrote: "We found the canvas provided too much freedom." [HN, opinion](https://news.ycombinator.com/item?id=41077524)

**How it's built.** Java, with Eclipse behind it. [repo](https://github.com/StevenReiss/bubbles)

**Status.** Alive as a research project: last commit 23 December 2026, 39 stars, no GitHub release. Licence: not confirmed. [repo](https://github.com/StevenReiss/bubbles)

**Opinions.** 414 points on Hacker News in 2010. [HN](https://news.ycombinator.com/item?id=1181742)

**Sources.** Linked above, and the [project page](https://cs.brown.edu/~spr/codebubbles/).

---

## 7. Microsoft Code Canvas

**What it shows.** All definitions of a project on one zoomable surface, edited in place. References, test coverage and traces are drawn on top. [maker's post](https://learn.microsoft.com/en-us/archive/blogs/kaelr/code-canvas)

**Zoom and layout.**
- The patent describes three steps: first the biggest things and how they relate, then attributes and methods without code, then code with an editor. Relation labels stay readable at every zoom. [patent](https://patents.google.com/patent/US8561015)
- "Each item on the canvas has one and only one location and is never duplicated (although it can be moved)." A team can share one canvas. The reason given is spatial memory: you remember where things are. [comparison by the maker](https://learn.microsoft.com/en-us/archive/blogs/kaelr/code-canvas-vs-code-bubbles-vs-debugger-canvas)

**Arrows.** Drawn as layers over the code. How clutter is avoided: not confirmed.

**Members.** The middle zoom step shows attributes and methods by name. [patent](https://patents.google.com/patent/US8561015)

**How it's built.** The patent names Microsoft Automatic Graph Layout. [patent](https://patents.google.com/patent/US8561015) The research paper could not be opened, so the rest is not confirmed.

**Status.** Dead. A research prototype from 2009–2010. No download was found. Why it stopped: not confirmed.

**Opinions.** A reader in 2012 was "still waiting for the Code Canvas". [comments](https://learn.microsoft.com/en-us/archive/blogs/kaelr/debugger-canvas-1-1-is-released)

**Sources.** Linked above.

---

## 8. Debugger Canvas

What was left of Code Canvas and Code Bubbles when it had to ship. The [paper](https://microsoft.com/en-us/research/wp-content/uploads/2016/02/p1064-213-deline.pdf) is honest about what failed.

**What it shows.** While you step through a program in Visual Studio, every method you enter opens as a bubble, with arrows for the calls. [paper](https://microsoft.com/en-us/research/wp-content/uploads/2016/02/p1064-213-deline.pdf)

**Zoom and layout.** Automatic, in the order of the calls. The canvas is not kept. You can save a picture of it. Same paper.

**Members.** This was a hole. "One such task was to inspect fields of a class, which don't show up in the method bubbles." A user: "Sometimes I need to see field definitions." People left the canvas to look at fields. Same paper.

**What they learned.** Same paper:
- A new canvas for every session was "clutter". They went back to reusing one.
- The "lonely bubble": one bubble and no hint what to do next. They added buttons for the previous, next and all callers.
- A survey inside Microsoft: of 72 people who had used it, 53 still did and 19 had stopped. Reasons included bugs, speed, and not knowing you could edit in a bubble.
- "The canvas idea is best embodied as a mode within the existing user experience."

**How it's built.** WPF, reusing the Visual Studio editor. In one test, starting to debug went from 1.5 to 3 seconds. Over 14,000 downloads. Same paper. (The paper's address refuses some automatic visitors with error 403. It could be read.)

**Status.** Dead. Version 1.1. In March 2013 the maker wrote that it "still only works with Visual Studio 2010". [post and comments](https://learn.microsoft.com/en-us/archive/blogs/kaelr/debugger-canvas-1-1-is-released) An official end notice: not confirmed.

**Opinions.** 22 reviews, about 3.5 of 5 stars. [marketplace](https://marketplace.visualstudio.com/vsgallery/4a979842-b9aa-4adf-bfef-83bd428a0acb) People asked for it outside the most expensive Visual Studio edition. [comments](https://learn.microsoft.com/en-us/archive/blogs/kaelr/debugger-canvas-1-1-is-released)

**Sources.** Linked above.

---

## 9. Haystack Editor

**What it shows.** A version of VS Code where editors float on an endless canvas. An editor holds a file or one symbol. Following a call opens the next editor and draws a line to it. [repo](https://github.com/haystackeditor/haystack-editor)

**Zoom and layout.** Zoom only makes things smaller, from 0.2 to 2.0. Seen in the workspace's `editors/common.ts`. Nothing simpler appears when you zoom out. The founder said this was planned. [HN](https://news.ycombinator.com/item?id=41652606) You arrange editors by hand. Canvases can be saved. [repo](https://github.com/haystackeditor/haystack-editor)

**Arrows.** Straight lines, only between open editors. Seen in `canvas/workspace.ts`.

**Members.** A symbol can be opened alone. Nothing special for fields was found.

**How it's built.** TypeScript. PixiJS behind, normal web editors on top. Full editing. [repo](https://github.com/haystackeditor/haystack-editor)

**Status.** The canvas editor looks abandoned. Last commit on the main branch 25 November 2024, 1,290 stars, licence PolyForm Strict (no changes, no sharing). [repo](https://github.com/haystackeditor/haystack-editor) The old address now leads to [a testing tool for coding agents](https://haystack.sh). No official end notice was found.

**Why it stopped.** In September 2025 the founder wrote about using the canvas for code review: "after testing it with a lot of engineers, we found that it was too confusing for code reviews. The main issue was just how alien the interface is!" [HN](https://news.ycombinator.com/item?id=45211762)

**Opinions.** From the [first](https://news.ycombinator.com/item?id=41068719) and [second](https://news.ycombinator.com/item?id=41648564) Hacker News threads (546 and 328 points): "way too many floating windows to manage". "I viscerally dislike manually arranging windows." And: "It doesn't make sense unless zooming out shows some higher level representation of the code." [HN](https://news.ycombinator.com/item?id=41652460)

**Sources.** Linked above.

---

## 10. CodeSee Maps

Also in `04_web_and_ai_maps.md`. Here only the map itself.

**What it shows.** Folders and files, with arrows from a file to the files it uses. [guide](https://github.com/Codesee-io/docs-maps/blob/main/docs/guide.md)

**Zoom and layout.** "Maps begin with most folders collapsed." You open and close folders by clicking, not by zooming. Files can be dragged. Code opens in a side panel. [guide](https://github.com/Codesee-io/docs-maps/blob/main/docs/guide.md)

**Arrows.** In a review map all arrows are shown at first. "Hide links between files" removes them, and selecting a file brings its own back. [review docs](https://github.com/Codesee-io/docs-maps/blob/main/docs/prs.md)

**Members.** Files on the map. A later VS Code extension put functions on a canvas, using the editor's language server. [repo](https://github.com/Codesee-io/vscode-functions) Fields: not confirmed.

**Other.** Tours, notes, labels, colors by last change, several people at once, sharing by link. In a review you mark files as read and a bar shows progress. [guide](https://github.com/Codesee-io/docs-maps/blob/main/docs/guide.md) · [review docs](https://github.com/Codesee-io/docs-maps/blob/main/docs/prs.md)

**How it's built.** Closed. Not confirmed.

**Status.** Dead as its own product. Bought by GitKraken, announced 14 May 2024. [press release](https://gitkraken.com/press/gitkraken-acquires-codesee-launches-devex-platform) codesee.io did not resolve on 24 December 2026. Why it ended: not confirmed. A post that seems to explain it could only be seen as a search result.

**Opinions.** None collected here.

**Sources.** Linked above.

---

## 11. GitHub Next: repository visualization

**What it shows.** A picture of a repository. Folders are circles. Files are circles inside them, sized by file size and colored by type. A GitHub Action makes it. [write-up](https://githubnext.com/projects/repo-visualization)

**Zoom and layout.** One fixed picture. d3 packs the circles, then a force step moves them. Names only show on circles that are big enough. Seen in `src/Tree.tsx`. [repo](https://github.com/githubocto/repo-visualizer)

**Arrows.** The write-up says showing all links at once is too cluttered, so they appear only when you point at a file. [write-up](https://githubnext.com/projects/repo-visualization)

**Members.** None. No types and no code.

**How it's built.** TypeScript, React, d3, SVG. [repo](https://github.com/githubocto/repo-visualizer)

**Status.** Dead. The repository is archived, last code commit 18 April 2023, MIT, 1,321 stars. [repo](https://github.com/githubocto/repo-visualizer) The write-up calls it a prototype.

**Opinions.** [Hacker News, 2021](https://news.ycombinator.com/item?id=28074827), 283 points. Rectangles waste less space than circles and are easier to label. Once you zoom you must pan, and then you lose the context. One large repository froze the browser.

**Sources.** Linked above.

---

## 12. CodeCity, and other cities

**What it shows.** A 3D city. A class is a building, a package is a district. Height is the number of methods, the base is the number of attributes, the color is the number of lines. [experiment report](https://www.inf.usi.ch/faculty/lanza/PUBS/M/Wett2010a.pdf)

**Zoom and layout.** You fly around. No code at the closest point was found. The first version used a treemap. A later paper says that with rectangle packing "new buildings force all existing buildings to move to make space for them, not keeping a perceivable relationship with the place they occupied before". [2022 paper](https://susi.usi.ch/documents/329624/files/Minelli_Lanza_2022_Elsevier_IST.pdf)

**Arrows.** Not confirmed.

**Members.** Only as sizes. You see how many there are, not which.

**Measured.** Compared with Eclipse and Excel: 24.26 % more correct answers, 12.01 % less time. [experiment report](https://www.inf.usi.ch/faculty/lanza/PUBS/M/Wett2010a.pdf)

**How it's built.** Smalltalk and OpenGL. [site](https://wettel.github.io/codecity.html)

**Status.** The original looks dead. No recent release was found, date not confirmed. Open versions: [GoCity](https://github.com/rodrigo-brito/gocity) (1,808 stars, last commit October 2025) and [JSCity](https://github.com/aserg-ufmg/JSCity) (1,402 stars, last push November 2019).

**Opinions.** None collected.

**Sources.** Linked above.

---

## 13. CodeCharta

**What it shows.** A 3D city where you pick what area, height and color mean. Also a flat view of dependencies. [repo](https://github.com/MaibornWolff/codecharta)

**Zoom and layout.** The dependency view is the useful part. Folders, files and declarations are boxes in levels, and what a box needs lies below it. Double-click opens a box. "A box keeps its place on screen when it opens or closes." Boxes can be dragged, and "Reset layout" undoes that. [dependency view docs](https://github.com/MaibornWolff/codecharta/blob/main/gh-pages/src/content/docs/docs/visualization/user-controls/dependency-view.md)

**Arrows.** Same docs:
- It starts with only the suspicious arrows: blue for cycles, red for arrows that point up. Normal ones are hidden.
- The box under the mouse shows all of its arrows.
- A closed box has a number for the cycles hidden inside it.
- An arrow between two closed folders stands for everything inside. Thicker means more.

**Members.** Classes and functions inside a file. Fields: not confirmed.

**How it's built.** TypeScript, Angular and Three.js for the page, Kotlin for the analysis. Runs on your own computer. [repo](https://github.com/MaibornWolff/codecharta)

**Status.** Alive. BSD-3, 613 stars, version 2.12.0 from 18 December 2026. [repo](https://github.com/MaibornWolff/codecharta)

**Opinions.** None collected.

**Sources.** Linked above.

---

## 14. Gource

**What it shows.** The git history as a film. Folders are branches, files are leaves, people appear when they commit. [site](https://gource.io)

**Zoom and layout.** A force layout that never stops moving. Seen in `src/dirnode.cpp`. [repo](https://github.com/acaudwell/Gource)

**Arrows, members, code.** None.

**How it's built.** C++ and OpenGL. [repo](https://github.com/acaudwell/Gource)

**Status.** Alive. GPL-3.0, 13,255 stars, last commit 18 December 2026. [repo](https://github.com/acaudwell/Gource)

**Opinions.** 173 points on [Hacker News](https://news.ycombinator.com/item?id=42557850) in December 2024. Our reading: nice to watch, not a tool for reading code.

**Sources.** Linked above.

---

## 15. Glamorous Toolkit

**What it shows.** Not a map. It's a place where you write small views for your own problem: a graph, a table, a tree. [site](https://gtoolkit.com) The README says "Code reading is the bottleneck." [repo](https://github.com/feenkcom/gtoolkit)

**Zoom and layout, arrows, members.** They depend on the view you write. Levels of zoom: not confirmed.

**How it's built.** Pharo Smalltalk with its own graphics. [repo](https://github.com/feenkcom/gtoolkit)

**Status.** Alive. MIT, 1,616 stars, v1.1.781, last push 24 December 2026. [repo](https://github.com/feenkcom/gtoolkit)

**Opinions.** None collected. Our reading: strong, but you have to program it before it helps.

**Sources.** Linked above.

---

## 16. SHriMP and Relo

Two research tools with opposite starting points.

**SHriMP** starts from everything. Boxes inside boxes, down to the code. The box you choose grows and the others shrink to make room. A box can switch between closed, its children, and its code. Arrows light up when you select a box. [paper](https://webhome.cs.uvic.ca/~mstorey/papers/kcap2001.pdf) Status: "This project has been retired and is no longer supported." [project page](https://thechiselgroup.org/shrimp)

**Relo** starts from one thing. All from its [paper](https://webhome.cs.uvic.ca/~mstorey/etx2005/papers-3/5%20Relo%20Helping%20Users%20Manage%20Context%20During%20Interactive%20Exploratory%20Visualization.pdf):
- Small handles on the selected box add its callers, its calls or its parents. A handle only shows if it would add something.
- **Members:** a class first shows only its name, then its public members, then a "15 members" menu to pick from. Long lists are split into groups of under 10, first by visibility, then by similar names.
- **Arrows:** inheritance goes up and down, calls go left and right.
- **Layout:** only new boxes are placed. What you moved stays. Changes are animated.
- Its criticism of SHriMP: showing all siblings at once "tends to overwhelm".

Relo was an Eclipse plug-in and later became part of a product called Architexa. [InfoQ](https://www.infoq.com/news/2010/06/architexa) Its old site now refuses visitors (error 403), so it looks dead.

**Opinions.** None collected.

---

## 17. Light Table

**What it shows.** The 2012 idea was a "drafting table" where functions are loose pieces. What shipped was an editor with tabs. [repo](https://github.com/LightTable/LightTable)

**Zoom, arrows, members.** The canvas never became the main screen, so there is nothing to compare.

**Status.** Dead. Archived, MIT, 11,680 stars, last release 0.8.1. [repo](https://github.com/LightTable/LightTable)

**Why the canvas was dropped.** The maker, who also built the prototype that became Debugger Canvas, says they tried the idea about four times. All from [Hacker News, 2014](https://news.ycombinator.com/item?id=7275240) and [a second comment](https://news.ycombinator.com/item?id=7275314):
- "You're trading one form of cognitive load for another."
- "One of those things that makes good intuitive sense, but bleeds to death from a whole bunch of paper cuts in practice."
- "The lack of locality really frustrated people."
- It does work for stepping through a program, because there is "a very definite flow".

**Sources.** Linked above.

---

## 18. Zoomout

**What it shows.** A map inside VS Code: app → areas → modules → files → functions. An AI makes the map. [repo](https://github.com/Hariom-Nagar211/Zoomout)

**What's new here: change.** After each AI turn, every box up the tree gets a badge: + ~ or −. A changed box gets a short note. A removed box stays as a ghost. New links are green and cut links are red. "Keep" clears it all. Names you wrote yourself are never overwritten. [repo](https://github.com/Hariom-Nagar211/Zoomout)

**Members.** Functions are the lowest level. Fields: not confirmed.

**Status.** Alive. MIT, 2 stars, last commit 23 December 2026. [repo](https://github.com/Hariom-Nagar211/Zoomout)

**Opinions.** None found.

---

## Seen briefly

- **Atlas (nakuls08)**: a tool with the name Strata had at first. An architecture board written by hand, not read from code. "Cards never move when more detail appears." Lines between the same two boxes merge and show a count. Above 160 lines it groups them one level higher and says so. MIT. [repo](https://github.com/nakuls08/atlas)
- **Wanderer**: VS Code extension, whole files on a canvas, full editing. Ctrl+click opens the definition next to where you were. If it's already open, it goes there instead of opening a second one. GPL-3.0, 1 star, last commit 27 May 2026. [repo](https://github.com/Jean-Tinland/vscode-extension-wanderer)
- **Code Canvas (extension)**: files and imports. Shows code only from zoom 0.65, before that "Zoom in to view code". The README says it isn't actively maintained. MIT, 14 stars. [repo](https://github.com/waLLxAck/code-canvas)
- **Primitive**: a codebase in VR. On Steam since 2019, 14 reviews. [Steam](https://store.steampowered.com/app/777890) The site now says "Primitive is back", as a 3D view for steering coding agents. [site](https://primitive.io) Not tried.
- **Cate**: an endless canvas for agents, terminals and editors. Not a code map, but it shows where the canvas idea is popular now. MIT, 2,290 stars. [repo](https://github.com/0-AI-UG/cate)
- **Codemap (research)**: placed files by the words in them. People expected folders. The layout was "surprising and often confusing". What they liked best: search results and calls drawn on the map. [study](https://arxiv.org/abs/1007.4303)

Named in searches but not examined: natto.dev, Spectral, RepoPan, GitMaps, territory.dev, Hypernovum.

---

## Comparison table

"—" means it doesn't apply. "?" means not confirmed or not found.

| Tool | What opens a box | Layout | Arrows at rest | Fields shown | Uses of one field | Closest zoom | Rust | Edit | Status |
|---|---|---|---|---|---|---|---|---|---|
| **Strata (ours)** | size on screen | automatic, columns | folder arrows far out, then only for the selection | yes, apart from functions | **yes, line by line** | code | yes | no | in work |
| CodeScape | size on screen | automatic, layers | all, faint | yes, above methods | not found | code | yes | not found | alive |
| blockviz | size on screen, gradual | automatic, layers | all, with trunks | yes | not found | value flow and code | yes | not found | alive |
| Zoom-in architecture | size of the children | automatic, packed | all, through the gaps | ? | ? | code | files only | parts, by hand | prototype |
| Codebase Atlas | zoom number, two limits | automatic, layers | ? | ? | ? | symbols | no | ? | alive |
| code-map | height of a line | automatic, treemap | none | no | no | code | any text | not found | alive |
| Code Bubbles | — | you, helped by pushing | only what you opened | own bubble | ? | code | ? | yes | alive |
| Code Canvas (Microsoft) | zoom, three steps | automatic, movable | layers on top | yes, middle step | ? | code | ? | yes | dead |
| Debugger Canvas | — | automatic, call order | the calls you stepped | **no, users missed them** | no | code | no | yes | dead |
| Haystack | never, only shrinks | you | only between open editors | ? | ? | code | ? | yes | abandoned |
| CodeSee | a click | automatic, movable | all, can be hidden | ? | ? | side panel | ? | no | dead |
| GitHub Next | — | circles | on pointing | no | no | files | any file | no | dead |
| CodeCity | — | treemap, 3D | ? | only as a size | no | class | ? | no | dead |
| CodeCharta | double-click | levels, movable | only cycles and upward | ? | ? | declarations | sizes | no | alive |
| Gource | — | force, always moving | none | no | no | files | any file | no | alive |
| SHriMP | a click, or the chosen box grows | nested | lit on selection | ? | ? | code | no | ? | retired |
| Relo | menus and handles | only new boxes move | only what you added | yes, in small groups | ? | code | no | yes | dead |
| Zoomout | levels | ? | new and cut links colored | ? | ? | functions | ? | names | alive |

---

## Ideas worth taking

Roughly in order of use for Strata. "Strata now" is from reading its own source on 24 December 2026.

**Zoom**

1. **Two limits instead of one** (Codebase Atlas). Open at one size, close at a clearly smaller one. Strata now has one limit per kind of box, so a small wobble right at the limit can switch it back and forth.
2. **Open when the children are readable** (Zoom-in architecture, CodeScape). Measure the children, not the box. A file with 40 small functions should open later than a file with 3 big ones. Strata now measures the box.
3. **Colored strips between "box" and "text"** (code-map). When code is too small to read, draw one thin colored strip per line. You see the shape of a function before you can read it.

**Staying in place**

4. **Only move what must move** (Relo, CodeCharta). After a save, keep everything where it was, place only what's new, and slide instead of jumping. Strata now packs each file again from the start, and the number of columns can change.
5. **A fixed order** (CodeScape). Entry points first, then a rule that never changes.

**Arrows**

6. **Click an arrow to see the calls behind it**, each with its line (CodeScape).
7. **Show the suspicious arrows first** (CodeCharta, CodeScape). Cycles and arrows that go up are what you'd want to know about. Normal ones can stay faint.
8. **A label at the edge of the screen** for an arrow that leaves it: "Stripe ×2 →" (Zoom-in architecture). Click it to fly there.
9. **Arrows through the gaps**, not over boxes (Zoom-in architecture, blockviz). More work than the others.

**Members**

10. **A limit with "+N more"** (CodeScape), or groups of under 10 (Relo), for closed types with many members.
11. **Tell your own types from standard ones** (blockviz). A `Camera` field matters more on a map than a `bool`. Looking through `Arc`, `Mutex` and `Option` helps here.

**Change**

12. **Badges up the tree, and ghosts for what was removed** (Zoomout). Strata glows for new lines, but a deleted function leaves no trace.
13. **"I've read this"** (CodeScape, CodeSee). A tick that goes away if the code changes again.
14. **Heat by rank** (code-map), if a "changed most" view is ever made.

**Getting around**

15. **The address names the view, and Back works** (blockviz). You can bookmark a function.
16. **Say why something is hidden**, with a way to show it (CodeScape).
17. **Saved sets** (Code Bubbles). "These five functions are what I'm working on."

---

## Mistakes to avoid

1. **Making people arrange things.** Code Bubbles users lost over 8 minutes to it in one study. It's the main complaint about Haystack. If boxes can ever be moved in Strata, it should be optional.
2. **Zoom that only shrinks.** Haystack. Far out has to say something simpler, not the same thing smaller.
3. **All arrows at full strength.** GitHub Next hid them. CodeSee needed a switch.
4. **A layout that moves everything when one thing is added.** Packing (the city paper) and force (Zoom-in architecture's test) both do this. People remember places.
5. **Placing things by a rule nobody expects.** Codemap used words instead of folders and confused people.
6. **Leaving fields out.** Debugger Canvas users left the canvas to look at them.
7. **A screen with no next step.** The "lonely bubble". Whatever is selected should show where you can go from there.
8. **Features nobody finds.** Four people stopped using Debugger Canvas because they didn't know they could edit in it.
9. **Colors that overwrite each other.** In Zoom-in architecture, selecting an arrow hid what kind it was.
10. **Clicking one line and getting another.** The risk of merged lines. If arrows share a path, a click should list all of them.
11. **Replacing the editor.** Debugger Canvas ended up recommending a mode, Haystack was "alien", Light Table went back to tabs. Strata sits next to the editor. That looks like the right side to be on.

---

## Could not be confirmed

- Why Code Canvas was never released. Its research paper and an article about code maps by the same group could not be opened.
- An official end notice for Debugger Canvas or for the Haystack canvas editor.
- When and why CodeSee stopped before it was bought.
- The licences of code-map and Code Bubbles.
- Zoom levels in Glamorous Toolkit.
- All speed and size numbers from makers. None were tested.
- "Not found" for uses of a field is from reading parts of the source, not from running the tools.
