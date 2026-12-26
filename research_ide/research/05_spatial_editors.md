# Editors that are not a list of files with tabs

Who tried it, what happened, and what it means for editing on the map.

**How to read this**
- Looked up on 26 December 2026. Stars and dates are from that day.
- **Read** = the page, paper, issue or source file was opened. **Claimed** = the maker says it, not tested. **Opinion** = one person. **Our reading** = a conclusion drawn here, nobody tested it.
- No tool was installed or run, except rustfmt on a tiny test file.
- The two Microsoft papers and the JetBrains forum refuse some automatic visitors. They were read, the Microsoft ones through web.archive.org.
- Not repeated here: `research/02_canvas_and_zoom.md` (Code Bubbles, Patchworks, Code Canvas, Debugger Canvas, Haystack: what they show and how they place things), `research/05_what_helps_people_understand_code.md` section 2 (the test numbers), `07` (memory, getting lost), `08` (zoom, flights, labels). Those are called "file 02", "file 05" and so on.

## The short version
1. **Nobody has shown that a whole editor on a map beats tabs.** The good results are for seeing several functions side by side. In all of them zoom was absent or switched off.
2. **Pieces of a file work when the file stays the truth.** Zed does this every day for many people. Tools that replaced the file (Smalltalk, Unison, MPS) work too, but only inside their own world.
3. **Hide the whole file, and people ask for it back.** Seen with Code Bubbles, Light Table, Haystack and Debugger Canvas. So "zoom in and it's a normal text file" is the strongest part of the idea.
4. **The same small things break every time**: comments above a function, jumping back, line numbers, saving a file that was deleted, autosave.
5. **One global undo is dangerous.** People expect undo to act on what they are looking at.
6. **The mouse is the first complaint** of experienced developers. Haystack got it in both of its launches. (For the others nothing was found either way.)

## 1. Who tried, and what happened

### Code in pieces, on a surface

| Tool | What it is | What happened |
|---|---|---|
| **Code Bubbles** (2010, still worked on) | functions as separate boxes on a wide surface | Good numbers with 20 students (file 05). Still one professor's project: 39 stars, last commit 24 Dec 2026 ([repo](https://github.com/StevenReiss/bubbles)). Never became a product |
| **Debugger Canvas** (2011-2013) | the same, inside Visual Studio, only while debugging | Dead. 341 people inside Microsoft downloaded it, 99 answered, 72 had used it, 53 still did. Reasons to stop, by number of people: didn't know you could edit in a bubble 4, bugs 4, slow 4, screen too small 2, "didn't work for me" 2 ([paper](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/p1064-213-deline.pdf), read) |
| **Light Table** (2012-2016) | promised a "drafting table" where the unit is a function, not a file | See below. Archived ([repo](https://github.com/LightTable/LightTable)), 11,679 stars |
| **Haystack** (2024-2025) | VS Code on an endless canvas | Canvas abandoned, company moved on (file 02). See below |
| **Whiteboard** (2026, alive) | a canvas where AI assistants draw diagrams linked to code. 3,721 stars | You **cannot edit files** in it ([readme](https://github.com/devdotfast/whiteboard), read). It launched as an "IDE" and dropped the word within a day, because people asked how an IDE can't edit ([thread](https://news.ycombinator.com/item?id=49836312)) |
| **STAX IDE, and many like it** (2026) | terminals and browsers on a zoomable canvas ([site](https://staxide.com)) | The new wave. It's a window manager for running several AI assistants. The code itself is not on the canvas |

**Light Table is the most useful story.**
- The promise, April 2012: "We shouldn't need to limit ourselves to a world where the smallest moveable unit is a file." It named Code Bubbles and wanted to go further ([post](https://chris-granger.com/2012/04/12/light-table-a-new-ide-concept/)).
- November 2012, a full rewrite: "Unlike the stricter table mode that existed in 0.1.0, you now have the freedom to simply eval from any file". The news was: open any file, find, tabs ([post](https://chris-granger.com/2012/11/05/meet-the-new-light-table/)).
- February 2013: a file tree and fuzzy file search, "the fastest experience we've seen" ([post](https://chris-granger.com/2013/02/27/light-table-030-experience/)).
- October 2014: the team moves on to another project ([post](https://chris-granger.com/2014/10/01/beyond-light-table/)).
- In 2014 its maker, who also built the prototype behind Debugger Canvas, said why call-flow layouts frustrated people: with changing data and callbacks, the code that matters is often not in the call chain. "It ended up being a square peg in a round hole" (spelling corrected), and he decided against it "for the way we program now" ([comment](https://news.ycombinator.com/item?id=7275314)).
- So in under a year it went from "no files" to files, tabs and fuzzy find. What people kept was results shown inside the code.

**Haystack, in its users' words** (all [opinions](https://news.ycombinator.com/item?id=41068719), two threads with 546 and 328 points):
- For: "looks better than tabs". "I like that I can just 'pin' the method to the side, and can glance at it."
- Against: "Too much dependency on a mouse for me." "This looks way too mouse reliant." "LSP + keyboard-driven interface is miles ahead" ([comment](https://news.ycombinator.com/item?id=41648887)).
- Someone who knows visual editors: people zoom out and back in "almost without fail". Jumping between symbols by command is what normal editors do already ([comment](https://news.ycombinator.com/item?id=41075330)). The founder: "everything gets incredibly tiny if you zoom out", and "I did not realize how undiscoverable zooming is" ([1](https://news.ycombinator.com/item?id=41075240), [2](https://news.ycombinator.com/item?id=41075353)).
- Small screens: "It might just not work well on a laptop screen" ([comment](https://news.ycombinator.com/item?id=41650098)).

### Code without files

| Tool | What it is | What happened |
|---|---|---|
| **Smalltalk** (Pharo, alive) | a browser that shows one method at a time | Works for decades, and still has the same complaint: "What I want is to be able to see a lot more source on my screen than one method at a time". The wish: methods "displayed one above the other - simulating a text file" ([2012 thread](https://lists.pharo.org/hyperkitty/list/pharo-dev@lists.pharo.org/message/KGAX5G6TQOHJYKGGQR57EWE6EEMN4UNL/)) |
| **Unison** (alive, 2.0 in Nov 2026) | code lives in a database, not in files | You still write in a **normal text file in a normal editor**: the tool puts a definition into a scratch file, you change it, it goes back ([tour](https://www.unison-lang.org/docs/tour/), [maker](https://news.ycombinator.com/item?id=39294670)) |
| **JetBrains MPS** (alive) | you edit the syntax tree, not letters | See section 2. Used for special languages |
| **Hazel** (alive, research) | like MPS, but close to normal typing | See section 2. Its own language only |
| **Dion** (2020-2021) | a new format instead of text, with views at several levels of detail | Gone. The site no longer answers. The last good copy says "2020 - 2021" ([archive](https://web.archive.org/web/20230601000000/https://dion.systems/)). No goodbye post was found |
| **Enso, once Luna** (alive as a company) | text and a graph of boxes are the same program | Now sold as "Self-Service Data Prep and Blend built for Data Teams" ([site](https://enso.org)). Not a general programming tool any more. Last nightly build 5 Aug 2026 |

Our reading: tools that dropped the file survived only where they own the whole language. Rust has files, `mod`, git and rustfmt. **The `.rs` file must stay the truth.**

### Structure editors: what the tests say

| Study (read) | People | Result |
|---|---|---|
| [Berger and others 2016](https://gup.ub.gu.se/file/206790), MPS against a normal editor | 14 students and 5 professionals | After 45 minutes of training, no significant difference. The professionals, with about a year of MPS, were 3 and 1.8 times faster than the text group on the two hard tasks. Fewer typos. But people **deleted more than they meant to**, because the cursor jumped |
| [Petro, Porubän 2024](https://drops.dagstuhl.de/storage/01oasics/oasics-vol120-slate2024/OASIcs.SLATE.2024.5/OASIcs.SLATE.2024.5.pdf), MPS, a teaching language | 83 first-year students in all, fewer per group | About 30% faster, no syntax errors. Yet only **3 would choose it**, 3 weren't sure, the rest wanted the text editor. Complaints: deletes too much, can't select code with the mouse, copying |
| [Moon and others 2023](https://hazel.org/papers/teen-tylr-vlhcc2023.pdf), close to normal typing, against VS Code and MPS | 10 | Typing new code: all about equal. Changing code: better than MPS on two of three tasks, and possibly slower than VS Code on one. More demanding than VS Code |

The same lesson three times: **the closer to plain typing, the better it's accepted.** Being faster didn't make people want it.

### Maps, 3D and graphs for code
- **Sourcetrail** ended in September 2021. Their own words: the company had closed and they had other jobs, the tool had "many tech dependencies, which require constant attention", several platforms and languages, "rather hard to maintain", and in the end they "lost interest" ([post, archived](https://web.archive.org/web/2021id_/https://www.sourcetrail.com/blog/discontinue_sourcetrail/)). So it wasn't rejected by users. It died from upkeep. More in `01_desktop_explorers.md`.
- **Primitive** (code in VR): the newest things found are from 2019 ([article](https://roadtovr.com/primitive-vr-source-code-data-visualization-collaboration/)). No end notice found. Not confirmed dead.
- **Nuanced**: gives a code graph to AI assistants, not to people. The [YC page](https://www.ycombinator.com/companies/nuanced/jobs) lists it as active (seen in search results only). Not a canvas.
- **Arcaide** (July 2026): call graphs at several levels, made from the code. **Not editable** ([thread](https://news.ycombinator.com/item?id=48848224)).
- **Glamorous Toolkit** (alive, last commit 24 Dec 2026): the most serious living try at "many small editors in one long scrolling page". A long-time user: the text editing is "usable, but nowhere near" Emacs, with no multiple cursors, so they open methods in Emacs from it ([comment](https://news.ycombinator.com/item?id=49036649)). Its bug list is a gift for us, see section 2.
- **Obsidian Canvas and tldraw** with code in them: only general canvases were found, no working code editor with rename, errors and so on. Not found is not proof.

**The pattern in 2026:** new canvas tools either arrange AI assistants, or draw code you can't edit. In this search no living tool was found that zooms from a whole project down to the text **and** lets you edit it. That is a gap, and also a warning: file 02 lists several that zoom, and none of them edits.

## 2. Editing pieces of a file apart from each other

### Three ways to do it

| Way | Who | Good | Bad |
|---|---|---|---|
| **A. The file is the truth, a piece is a window onto it** | Zed, Haystack, Code Bubbles (with Eclipse behind it), and before it Desert, whose edits went "back to the original files" ([paper](https://cs.brown.edu/people/spr/codebubbles/icsefinal.pdf)) | git, rustfmt and other editors keep working. Order is never a question | the window must move along when text above it changes |
| **B. The pieces are the truth, the file is made from them** | Smalltalk, Leo (its `@others` line means "put all the pieces here", [tutorial](https://leo-editor.github.io/leo-editor/tutorial-basics.html)), Unison | total freedom | someone else edits the file and you must merge. Order and comments need extra storage |
| **C. The syntax tree is the truth** | MPS, Hazel | no broken syntax | feels wrong to type in (section 1) |

**Strata should do A, and nothing else.** One text per file in memory. A box on the map is a start and an end in that text. Everything below follows from this.

### How the two key examples work

**Zed multibuffer** (alive, used daily by many)
- A list of excerpts from many files in one scrolling page. Editing changes the real file and every open copy. One save saves all of them. Cursors can be in all excerpts at once ([docs](https://zed.dev/docs/multibuffers)).
- In April 2026 Zed made its own rule stricter: excerpts of one file must be **in file order, together, and never overlap**. Then each place in a file belongs to at most one excerpt ([PR 52364](https://github.com/zed-industries/zed/pull/52364), read). A good rule to copy.
- Loved: "It now feels wrong to use an editor that doesn't have it" ([opinion](https://news.ycombinator.com/item?id=44663163)). Not by all: "very annoying for fast lookups" ([opinion](https://news.ycombinator.com/item?id=47959172)), "I double click various places in the UI until it goes to the file" ([opinion](https://news.ycombinator.com/item?id=44661043)).
- Note what it's loved for: search results, errors, changes. **Short lists that answer a question**, not a whole project cut in pieces.

**Code Bubbles**
- Edits in one bubble show up in all others of the same function. Long lines wrap in the view only, the file isn't touched.
- **New function:** put a new line at the bottom of a method, start typing a declaration, and it "buds" off into its own bubble. Or type a name that doesn't exist yet and get an empty bubble.
- With 23 professionals: they liked it, but some still wanted the whole file, mostly for writing a new class and for skimming. The authors then built a bubble for the whole class. (All from the [paper](https://cs.brown.edu/people/spr/codebubbles/icsefinal.pdf), section 6.1 and 7.3.1.)
- They stored a bubble by its full name, and wrote themselves that this breaks when a function is renamed, moved or deleted. Strata's saved places have the same risk.

### What goes wrong, one by one

| Topic | What happened to others | For Strata |
|---|---|---|
| **Comments above a function** | Haystack showed only the function. A user, about Rust `///` among others: to read them you must go up to the file, "which breaks function call arrows" ([issue 49](https://github.com/haystackeditor/haystack-editor/issues/49)) | A box starts at the first comment line above it. rust-analyzer already has a rule: comments directly above belong to the item, an empty line ends that, except before a `///` comment ([source](https://github.com/rust-lang/rust-analyzer/blob/master/crates/parser/src/shortcuts.rs)) |
| **What lies between items** (`use`, `mod`, `//!`, loose comments, attributes) | A reader of whole files: closeness in the file "tells part of the story not captured at the method level" ([opinion, 2026](https://news.ycombinator.com/item?id=47263936)) | Every line belongs to a box. `use` and `mod` get a thin "top of the file" box. Loose comments go with the item below. **If a line is in no box, it's invisible and will be broken by accident** |
| **Order** | Zed forbids excerpts out of order | Boxes in the split view stay in file order. Rust lets items stand in any order, except `macro_rules!`, where order matters ([reference](https://doc.rust-lang.org/reference/items.html)). So moving a function is nearly always safe, but must be a clear act, never a side effect of dragging a box |
| **New function** | Code Bubbles: buds from the one above | Type below the closing `}` in any box. The text goes right after it in the file. When it parses, it becomes its own box. Same `impl` if you started inside one |
| **Broken syntax while typing** | An editor that needs valid code loses its boxes at the first `{` | **Strata reads code with `syn`, which gives nothing back for a file with one error** ([docs](https://docs.rs/syn/latest/syn/fn.parse_file.html)). For the map that's fine, it keeps the last good one. For editing it isn't. Tree-sitter and rust-analyzer's parser both read broken code ([1](https://tree-sitter.github.io/tree-sitter/), [2](https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/syntax.md)). And while you type in a box, its edges only move with the text. New boxes appear when the code is whole again |
| **Saving** | Zed: a file deleted elsewhere **came back** when the multibuffer was saved. Reported in [2022](https://github.com/zed-industries/zed/issues/5297) and again in [2024](https://github.com/zed-industries/zed/issues/9101). Autosave that some users see fail in these views is [still open](https://github.com/zed-industries/zed/issues/53413) | Save per file, not per view. A deleted file loses its boxes at once |
| **Changed on disk while you edit** | Zed kept showing old text after an undo made the file "clean" again ([issue 48697](https://github.com/zed-industries/zed/issues/48697)) | "No resync button" needs a rule for this case. Not typed in: reload. Typed in: merge or ask, never silently |
| **Undo in small editors** | Glamorous Toolkit lost the undo history when a method **scrolled out of view** and when it was **saved**. After **formatting**, undo left broken code ([3181](https://github.com/feenkcom/gtoolkit/issues/3181), [3180](https://github.com/feenkcom/gtoolkit/issues/3180), [2555](https://github.com/feenkcom/gtoolkit/issues/2555), all closed since) | Undo lives with the text, never with the box on screen. Boxes come and go as you zoom |
| **Formatting** | rustfmt refuses a file with a syntax error and leaves it as it was (tried here with 1.11.0). Formatting only a part needs a nightly tool, off by default ([setting](https://rust-analyzer.github.io/book/configuration.html)) | Format the whole file on save, then apply **only the lines that differ**, so the cursor and the boxes stay put |
| **Search** | SHriMP had no text search, and it hurt people (file 05) | Two kinds: in this box, and everywhere. Results as a list you can edit, like Zed |
| **Selecting across boxes** | Nothing good was found. Zed can, because its pieces are one long page | In a column of boxes in file order: let it run from one box to the next, as in the file. Between columns: don't. Zoom in instead |
| **Copy and paste** | MPS: copying was a complaint in the student test | Copy gives plain text. Pasting a whole function below another adds it to that file |
| **Many cursors** | Zed: works over all excerpts. Glamorous Toolkit: missing, and an expert leaves because of it | Cheap if all text is one kind of thing inside. But rename (F2) covers the main need |
| **Line numbers, brackets, folding** | Haystack: relative line numbers, folding and even **F2 rename** broke in cut-out pieces. A user found why for folding: line 1 of the piece was mixed up with line 1 of the file ([12](https://github.com/haystackeditor/haystack-editor/issues/12), [17](https://github.com/haystackeditor/haystack-editor/issues/17)) | Inside Strata, use **only** places in the file, never places in the box. Show the file's line numbers |
| **Back and forward** | Haystack: no longer worked inside a file ([23](https://github.com/haystackeditor/haystack-editor/issues/23)) | One trail for the map and the text |
| **"Where's the rest of my file?"** | Eclipse has a switch that shows only the chosen method. Search shows many forum threads from people who hit it by accident and thought their code was gone (seen in search results only, the pages didn't open) | Say plainly "1 of 14 in cart.rs", and make the way out one key |
| **Always the piece, never the file** | "I never want the 'zoomed in' version of a file" ([issue 48](https://github.com/haystackeditor/haystack-editor/issues/48)) | "Go to" lands in the whole file, scrolled to the place. The owner's idea already says this |

### So is editing in the split view worth it?
Yes, for **small changes while you read**: a wrong name, a missing `?`, a comment. In Debugger Canvas this was possible, and "didn't know I could edit" was one of the top three reasons to leave. So it must be visible: click into the code, the cursor blinks.

For **writing new things** people went back to the whole file every time it was studied. Don't fight that. Make Enter or double click bring you there with the cursor on the same letter.

## 3. From the map to text and back

File 08 has the numbers for flights (about half a second, never a jump) and labels. File 07 has the trap of text that is almost readable. New here:

**What studies say**
- The big review of zoomable screens ([Cockburn, Karlson, Bederson](https://www.microsoft.com/en-us/research/wp-content/uploads/2008/01/cockburn-ComputingSurveys09.pdf), read): "zooming is easy to do badly, as indicated by many studies in which it has performed poorly". Zooming hides one view to show the other, so your head must connect the two.
- Animation helps people understand where things are. The same review found "no evidence that it also aids task performance time". File 08 has one test where moving was faster than jumping. So: good for not getting lost, not a promise of speed.
- "Desert fog" is the known name for being zoomed into a place with nothing to orient you. The cure in that review: make it impossible to get to empty places.
- When people must remember several places, several views at once beat zooming back and forth (file 08, Plumlee and Ware).
- **Small screens:** 24 people searched on a tiny screen. They were faster **without** the overview window, because the detail got more room ([Büring and others 2006](https://kops.uni-konstanz.de/entities/publication/4944effb-4bcc-4178-b515-5e27508b8e7f), abstract). On a laptop, the text needs the whole window and the side panel must be easy to close.
- **Zooming a lot, tiredness, feeling sick:** no study on normal screens was found. Only headset studies, which don't carry over. The web guideline on motion (file 08) stays the best advice.
- **Keyboard:** no study was found that compares keys against zooming for code. The opinions are many and all point one way (section 1).

**What an experienced developer loses against tabs and fuzzy find**

| They have today | On a map, unless we do something |
|---|---|
| Any file in under 2 seconds: a key, 3 letters, Enter | flying, looking, aiming with the mouse |
| Hands never leave the keyboard | zoom and pan are mouse things |
| Jump back with one key, exactly to the letter | back means "the place", not the cursor |
| Two files side by side, both full size | one place on screen at a time |
| A file is always the same: scroll, search, line 214 | the same file looks different at each zoom |
| Muscle memory of 10 years | everything new |

(The left side is common practice, not a measurement. No study was found that counts it.)

So the map must be **a second way, never the only way**. Every trip by zoom needs a trip by keys that is just as fast. Debugger Canvas ended at the same place: "the canvas idea is best embodied as a mode within the existing user experience" ([paper](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/p1064-213-deline.pdf)).

**Good rules for the switch**
1. The line under the mouse, or the cursor, **stays at the same height on screen** while the file splits or joins. (Our reading, nobody tested it.)
2. Double click a file: fly in half a second or less, land in plain text with the cursor there. Escape: back to exactly where you were.
3. In plain text the wheel **scrolls**. Only Ctrl+wheel or a pinch zooms. In a map people expect the wheel to zoom, in text they expect it to scroll, and one gesture that does both by zoom level will surprise. (Our reading.)
4. Typing never moves the camera, and never changes the layout of other boxes until you stop.
5. Something must show that you can zoom. Haystack's founder found out too late that people didn't see it.

## 4. One Ctrl+Z for text, boxes and notes

### Who does what

| Tool | How undo works |
|---|---|
| **VS Code** | One history per file. A change over several files is one shared step. The code can ask "undo in all files, or only this one?" ([source](https://github.com/microsoft/vscode/blob/main/src/vs/platform/undoRedo/common/undoRedoService.ts), read). A [bug report from November 2026](https://github.com/microsoft/vscode/issues/346753) says a mistake stops that question from ever showing, and everything is undone at once |
| **VS Code's file list** | Ctrl+Z there undoes creating files. People pressed it in the wrong place and lost files: "I lost a lot of codes" ([2020](https://github.com/microsoft/vscode/issues/112706), [2021](https://github.com/microsoft/vscode/issues/115457)). There is now a setting to switch it off |
| **IntelliJ** | Per file, plus big steps over many files. If one of those files was changed afterwards, undo refuses: "Cannot undo. Some files were changed". People were angry for years, mostly because it didn't say which file. In 2003 a user recalled that undo **had once been global over the project and was changed to per file because many users asked** ([thread](https://intellij-support.jetbrains.com/hc/en-us/community/posts/206983415/comments/206759255), [2006](https://intellij-support.jetbrains.com/hc/en-us/community/posts/206235519/comments/207019909)). One person's memory, but it fits the rest |
| **Zed multibuffer** | Two histories: one in the page of pieces, one in each file. Undo in the page goes back **to** that step in each file, so later edits made in that file are undone too (our reading of [the code](https://github.com/zed-industries/zed/blob/main/crates/multi_buffer/src/transaction.rs)) |
| **Zed's file list** | Its own history. Undoing "new file" moves it to the **trash**, not away ([docs](https://github.com/zed-industries/zed/blob/main/docs/src/project-panel.md)). It was the most wanted undo request there, 174 votes ([issue](https://github.com/zed-industries/zed/issues/5039)) |
| **Figma** | The closest to the wish. One history for the whole canvas. When they put a code editor on it, they **threw out the code editor's own undo and used Figma's** ([German version of their post](https://www.figma.com/de-de/blog/building-figmas-code-layers/), read) |
| **Figma's rule** | "If you undo a lot, copy something, and redo back to the present, the document should not change" ([post](https://madebyevan.com/figma/how-figmas-multiplayer-technology-works/)) |
| **tldraw** | One history. Marks say where a step begins, so a drag is one step. Some changes can be left out of it ([docs](https://tldraw.dev/sdk-features/history)) |

### What people expect
- 21 people, 1,460 hours of coding logs: they go back to older code **10 times an hour**. A third of that is by hand, not with undo. And 9.5% can't be done with normal undo at all, because something newer is in the way ([Yoon, Myers 2014](https://doi.org/10.1109/VLHCC.2014.6883030), abstract).
- With a tool to undo one old change and keep the newer ones, people were twice as fast ([Yoon, Myers 2015](https://doi.org/10.1109/icse.2015.43), abstract). Own tool.
- On a big shared surface, people wanted neither "undo everything" nor "undo mine", but **undo here**. The version that used what's in view was liked most. The one that guessed groups made the most mistakes ([Seifried and others 2012](https://doi.org/10.1145/2207676.2208690), abstract). Several people at a wall, so only a hint for one person at a map.
- No study was found on one timeline that mixes code edits with moving boxes and notes.

### The danger, in one example
You change a line in `cart.rs`. You fly to `shop.rs`, move a box, write a note. You see a typo you made earlier in `cart.rs`, go back, press Ctrl+Z twice. With one plain timeline your note is gone and the box jumps, somewhere off screen, and the typo is still there.

### What fits Strata (our reading)
One **list** of everything, in order, but Ctrl+Z picks from it by where you are:
1. Cursor in code: undo the last change **to that file**. A rename over many files is one step, and it says so: "Undid rename in 7 files".
2. No cursor, you're on the map: undo the last thing on the map (box, note).
3. **Never undo something you can't see without showing it.** Fly there, or say it in one line.
4. A change over many files that can't be undone cleanly: say which file is in the way, and offer the rest.
5. Undoing "new file" goes to the trash.
6. Moving the camera is not a step. That's what Back is for. (Users of 3D tools report the same there: camera moves aren't undone. Seen in search results only.)
7. The history panel shows the **one** list, mixed, with everything. Click a step to go back to it. This is where the owner's wish for a single history really lives.

Today Strata keeps 60 steps, each a full copy of boxes and notes. Fine for that. Text needs small changes instead ("at this place, this became that"), per file.

## 5. The honest verdict

**Has never worked for others**
- **No files at all**, for a language that has files. Light Table went back in under a year. Dion is gone.
- **Arranging windows by hand** on an endless surface (file 02, and all of Haystack's threads).
- **Zooming as the main way to move**, for people who already know where they want to go.
- **The canvas as the whole editor.** Every one stayed research, became a mode, or closed. No test shows it beats an editor with tabs. The one direct test found no difference (file 05).
- **Living off it.** Light Table, Haystack, Sourcetrail and Debugger Canvas all had many fans and all stopped. Reasons given: a new project, "too alien", upkeep, bugs and speed.

**Has worked**
- **Several pieces of real code on screen together**, placed by the tool (Code Bubbles, Patchworks, Zed).
- **Editing in a list of pieces that answers a question** (Zed).
- **A canvas as a mode** for long call paths and strange code (Debugger Canvas).
- **One undo for a canvas with code in it** (Figma).
- **A piece as a window onto the file**, not a copy.

**What is different this time**
1. The whole file as normal text is the **closest zoom level**, not an extra someone had to beg for. Haystack had whole files too, but zooming out only made them smaller.
2. The map draws itself. Nobody arranges windows.
3. rust-analyzer brings rename, errors and go-to for free. The older tools had to build or borrow theirs.
4. Rust lets items stand in any order (except `macro_rules!`), so cutting a file in pieces is safer than in many languages.
5. Drawing is native. Slow and buggy was a top reason to leave.
6. People now read more code that they didn't write. A map helps with exactly that. (Our reading, no number for it here.)

**What is not different:** upkeep. An editor is judged against 20 years of polish: cursor, selection, input methods, clipboard, big files, undo. That is the largest part of the work and none of it is spatial. Sourcetrail died of upkeep alone, with two makers and only reading, no editing.

**So:** "a map you can edit in" is a good bet. "A full IDE that replaces RustRover" is a bet everyone here lost. The first can grow into the second. It can't start there.

## What Strata should take from this
"Hard" is a guess from reading, in steps: easy, medium, hard, very hard.

### Must have
| # | What | Why | How hard |
|---|---|---|---|
| 1 | **One text per file, boxes are windows onto it** (start and end that move with the text) | every tool that lasted beside git does this | hard, and it comes first. Everything else stands on it |
| 2 | **The whole file as plain text, one key away from anywhere**, cursor on the same letter | people asked for it back in four tools | hard: this is a real text editor |
| 3 | **A parser that reads broken code** (tree-sitter or rust-analyzer's), only for the edges of boxes. `syn` can stay for the map | otherwise boxes vanish while you type | medium |
| 4 | **Every line belongs to a box**: `use` and `mod` on top, comments with the item below | Haystack's users lost their `///` | medium |
| 5 | **Fuzzy "go to anything" by keyboard**, landing in text. And keys for in, out, back | the loudest complaint about Haystack | easy to medium |
| 6 | **Undo by where you are, history as one list**, and kept with the text, not the box | a blind global undo loses work | medium |
| 7 | **Save per file, atomically, and a rule for "changed on disk while I type"** | deleted files came back, stale text stayed | medium |
| 8 | **A visible cursor and a plain hint that you can type here** | "didn't know I could edit" | easy |

### Great
| # | What | Why | How hard |
|---|---|---|---|
| 9 | **Editing in the split view**, for small changes | the owner's favourite, and possible once 1 to 4 stand | medium after those |
| 10 | **An editable list of pieces for a question**: all uses of `Cart`, all errors, all changes | the most loved part of any tool here | medium after 1. Maybe the best thing in this file |
| 11 | **Two or three pieces side by side**, placed by Strata | the only layout with good test numbers | medium |
| 12 | **New function: type below the last `}`**, it becomes its own box | tested with professionals, they liked it | easy after 3 |
| 13 | **Format the whole file on save, apply only what differs** | nothing jumps | medium |
| 14 | **The line you look at stays put** while the file splits or joins | not getting lost | medium |

### Skip
| What | Why |
|---|---|
| Making code only editable as a tree | faster in a test, and still only 3 of the students wanted it |
| Code in a database, or in `.strata` | `.rs` files are the truth. `.strata` holds places and notes only |
| Free floating code windows | arranging is work |
| Dragging a box to reorder the file | too easy to do by accident. Moving a box is for the map, moving a function is a command |
| Selecting text across columns of boxes | nobody solved it. Zoom in instead |
| Wrapping long lines to fit narrow boxes | matter of taste: most of the 23 professionals didn't mind, three found it distracting ([paper](https://cs.brown.edu/people/spr/codebubbles/icsefinal.pdf)). Make boxes wide enough for rustfmt's 100 letters instead |
| Zooming with the plain wheel inside text | the wheel scrolls text everywhere else |
| 3D, VR | nothing found that helps anyone write Rust |

### A good order
1 → 2 → 5 → 6 and 7 → 3 and 4 → 9 → 10. After step 7 it's a small, honest editor with a great map. Only then does the split view get its cursor.

**A cheap first step:** let double click open the file at that line in the editor people already use. It shows whether they come back to the map, before a single key is handled. (Our reading.)

## Traps
1. **Building the exciting half first.** Typing in boxes is the demo. A cursor that loses text is the end of trust.
2. **`syn` in the typing path.** One open brace and it gives nothing.
3. **Two kinds of line numbers**, in the box and in the file. It broke folding and rename in Haystack.
4. **State that lives on the box.** Boxes disappear when you zoom. Cursor, undo and unsaved text must not.
5. **A box that grows while you type and pushes its neighbours.** Things must stay put (file 07). Let it grow over free space first, tidy up later.
6. **Saving things nobody sees.** Say "3 files changed", and which.
7. **Ctrl+Z that changes something off screen.**
8. **Saved places by name.** `Cart::update` gets renamed and its note is lost. Update them in the same step as the rename, and keep a second clue: the file, the signature.
9. **Editing at sizes where text is hard to read.** Below about 9 to 10 pixels (file 07) a click should bring you closer, not give you a cursor.
10. **Calling it an IDE too early.** Whiteboard did and spent its launch day explaining. "A map you can edit" is true on the first day.
11. **Trusting "it feels great".** In one study here and five in file 07, liking and helping were not the same thing. Give five Rust people a real task, map against their own editor, and count.

## What could not be confirmed
- **Why Light Table dropped its function-level mode.** The timeline is from its own posts, no post explains the choice.
- **What happened to Dion.** No goodbye found.
- **Whether Primitive and Nuanced are still going.**
- **Eclipse's "only this method" switch**: known here only from search results.
- Read only as abstracts: Yoon and Myers 2014 and 2015, Seifried 2012, Büring 2006. Bederson's own look back at zoomable screens (2011) refused to open.
- **Figma's undo** was read in the German version of the post. How it treats a mix of typing and moving in practice was not tried.
- How Unison's own desktop app shows code. Not looked at.
- **No study found** for: zooming between a file and its pieces, tiredness from zooming on a normal screen, keyboard against zoom for code, one undo for text and canvas together, or editing in cut-out pieces of Rust.
