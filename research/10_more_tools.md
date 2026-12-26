# More tools like Strata

The second look, 25 December 2026. Round one (files 01 to 04) has about 80 tools. These are the ones it missed, or that are new.

How to read this: **[code]** = read in its source or its design documents. **[maker]** = what the maker says. **[user]** = what somebody else wrote.
**None of them was run.** Star counts are from that day and say more about luck than about quality.

## The short version

1. **The closest new relative is Blast Radius**, a paid program for Rust only: nested circles from packages to fields, with rust-analyzer if you want. It also **colors the map by where the time goes** when the program runs, and it can move modules and rename things.
2. **The best new idea comes from Maintrail:** calls numbered in the order they happen, with a sign for "in a loop", "only if" and "is awaited".
3. **ruscal finds something nobody else does:** which closure or function can arrive at a call like `(self.on_click)()`. Strata calls that "can't know" when a library is in between, but inside your own code it can be known.
4. **The whole field moved.** Most new tools are for people who don't understand the code an AI wrote for them. Many let an AI draw the map. People's first question about those is: how do I know it's true?
5. **That's Strata's chance.** Exact links for Rust, with code on the map, and nothing made up. We found no other open tool that has all of that.
6. CodeScape and blockviz, the closest relatives from round one, have been quiet since October.

---

## The ones that matter most

### Blast Radius

[Shop page](https://rawvoxel.gumroad.com/l/blast-radius), [video, 6 November 2026](https://daily.dev/posts/this-engineer-built-a-rust-tool-to-visualize-codebases-cdccegvn0). 10 dollars. Closed, so everything here is [maker].

- **Map:** circles in circles. Packages, modules, types, then their fields, variants and functions. Functions from `impl` blocks sit in their type, as in Strata. Group by module or by folder.
- **Links:** its own fast reader, or rust-analyzer. The maker says the fast one finds 97 % of the names, the video's page says about 95 %, and that rust-analyzer takes 40 to 60 seconds on the same code.
- **Pick a thing** and what depends on it lights up in rings: one step away, two steps, and so on.
- **Calls as cards:** a function, what it calls, unfolded step by step. Close to Strata's strip.
- **Time:** "Run your program under a sampling profiler and color the node graph by where the time goes."
- **Changing code:** rename, move a module, make a module a package. It refuses when that would make a circle.

**What it has and Strata doesn't:** the time colors, rings by distance, module or folder grouping, and changing code.
**What Strata has and its page doesn't mention:** reading the code itself while zooming, who changes a member line by line, a way from A to B, what changed since a commit, tours and rules.

Changing code is against Strata's rule that it only reads. The time colors aren't.

### Maintrail

[Repository](https://github.com/titaosahraoui/Maintrail), since 2 December 2026, Windows only for now. Reads Rust, TypeScript and Python; for exact links it asks rust-analyzer. [code, `docs/design.md`]

- **A walk from `main`**, or any function. Each arrow has a number: 1, 2, 3, in the order it happens. `a(b(), c())` is b, c, a.
- **Signs on the arrow:** a dashed line = only under some condition. ⟳ = in a loop. ⏱ = is awaited.
- They left Rust's `?` out of the conditions, "it would dash nearly every Rust edge". A good lesson: `?` is everywhere, so marking it says nothing.
- `map` and `for_each` count as loops. A closure handed on counts as "may never run".
- **A call through a trait** goes to the trait and to at most 5 types that have it.
- **Starting points** in a list: `main`, web addresses, commands.

Strata's D strip has the order already, but not "in a loop", "only if" and "awaited". All three are written in the code, so nothing has to be guessed.

### ruscal

[Repository](https://github.com/Kourion/ruscal), since 3 December 2026. A native window. C++, Rust, Python. For Rust it uses rust-analyzer's own building blocks directly, not through an editor's language. [code, `ARCHITECTURE.md`]

- **Follows functions that are passed around.** A closure is put in a field, the field is called somewhere else: it draws the way between them. It does this for function pointers, `Box<dyn Fn>` and `F: Fn`.
- **A call through a trait** shows every type that has it.
- **Tags instead of arrows.** Something everybody uses, like logging, fills the picture with arrows. Mark it as a helper and it moves to a corner; everyone who uses it gets a small tag.
- It's honest about limits: a call it only found by name is a long grey dash and says "by name". It doesn't run macros that need to be run, or build scripts.
- The first read of its own code takes about 15 seconds, a save 0.5 to 2. [maker]

### Projections, by GitHub Next

[Repository](https://github.com/githubnext/projections), since 14 November 2026, 1,426 stars, an early test. "Review code changes (without reviewing code)."

- Each "projection" shows **one side** of a change: the database, who depends on whom, the public functions. Not one map for everything.
- Three parts: take something out of the code, compare two versions of it, draw it. No AI needed.
- For Rust there's one for packages and one for the **public API**: which change breaks the people who use it? [code, list of built-in extractors]
- **An order to read in:** what most others depend on comes first.
- **A plan first:** write what the structure should become, and check afterwards if it did.

### dbgflow

[Repository](https://github.com/CbIRNik/dbgflow), 6 stars. Shows what a Rust program really did, as a graph you can play back. It listens to `tracing`, which many Rust programs use already. [maker]

Good idea, but you have to add it to the project. Strata may not change a project, so for us only things from outside would do: test coverage, or a profiler.

### cga

[Repository](https://github.com/OpenDevicePartnership/cga), 53 stars. Asks the compiler itself, after all generics are filled in: **can this program panic, and how do we get there?** Also inside libraries. [maker]

Strata's "where it can crash" only knows what's written in your own code. This is what the full answer takes: a special, unstable version of the compiler, and only for programs with a clear start. Too heavy for Strata, but good to know that it's possible.

---

## Tools about understanding, not about drawing

New since a few months, and all with the same complaint: code is written faster than people can read it.

| Tool | Idea | Worth it? |
|---|---|---|
| [kenmap](https://github.com/ShreeBohara/kenmap) | A map with fog where nothing shows that a person understands the code. Clears when you pass an exercise made from the project's own tests | The question is good. Measuring understanding is hard, and it says so itself |
| [fogline](https://github.com/fogline-dev/fogline) | The same fog, for teams, with points and badges | Points: no |
| [code-tutor](https://github.com/dnatag/code-tutor) | Short lessons next to the code, written by an AI, checked by a second one. Says when the code under a lesson changed | Lesson one is "follow one ordinary use through the main parts". That's the right first tour |
| [und](https://github.com/bayshores/und) | A map read from the code. A story in six steps. A quiz where every answer comes from links in the code | The quiz is possible without AI. Whether anyone wants one isn't known |
| [CodeRay](https://github.com/shestakoven/coderay) | An editor around a map: the AI shows its plan there, and later the map shows what nobody planned | Too big for us. "What did it touch?" isn't |
| [Birdview](https://github.com/Qiuner/birdview) | The AI draws its plan as a map before it starts. 628 stars | Drawn by the AI, not looked up |
| [Codiluce](https://github.com/codiluce/codiluce) | A map where you see AI helpers walk over the files they read | Nice to see. We found no proof that it helps |
| [cviz](https://github.com/faulknco/codebase-visualizer) | Drawn on the graphics card with wgpu, in Rust. Files lie close together when they often change together | "Changes together" is a good fact, a bad reason to place things: nobody expects it |
| [Whiteboard](https://whiteboard.build/) | Turns a very big pull request into pictures you can zoom into, down to the lines | Below |

**What people said about Whiteboard** on [Hacker News, 17 December 2026](https://news.ycombinator.com/item?id=50941287), 69 points: [user]

- "How can I trust the AI hasn't hallucinated the design?"
- The AI "might put every detail in the visual walkthrough, while the reader wants to see the big picture first"
- Somebody who worked on such a product before: people read less and less code, and faster review "wasn't solving a hair on fire problem"

So: a real need, but not everybody has it.

**What people said about another map**, "[Google Maps for Navigating Codebases](https://news.ycombinator.com/item?id=50703816)", 1 December 2026, 5 points: [user] real code is "far more complex" than a few lines between boxes. That's fair for every tool that stops at boxes.

---

## Also seen

Read only on their front page. Most guess links with tree-sitter, are weeks old, or are meant for AI assistants.

| Tool | One line |
|---|---|
| [Floorplan](https://github.com/haydenschmitty/floorplan) | 8,692 stars. An AI draws your app in plain words, for people who don't read code |
| [CodeFlow](https://github.com/braedonsaunders/codeflow) | 5,971 stars. Paste a GitHub address, get a map of files |
| [CodeVisualizer](https://github.com/DucPhamNgoc08/CodeVisualizer) | 703 stars. Flowchart of one function, Rust too |
| [GitDiagram](https://github.com/ahmedkhaleel2004/gitdiagram) | In round one. Now 20,654 stars, and makes videos |
| [CodeGlass](https://github.com/LittleBoy9/codeglass) | Folders, files, functions, then a numbered flow. In VS Code |
| [Strand](https://github.com/Biggest-Bee/Strand) | "What breaks if I change X", very fast on huge graphs |
| [Function Viewer](https://github.com/MCR-Project/function-viewer) | Functions as cards with wires between them |
| [Rocket](https://github.com/JasXTD/Rocket) | A git program in Rust that shows who uses whom at any commit |
| [code-slowmo](https://github.com/precious112/code-slowmo) | An AI makes an animation of code running |
| [probegraph](https://github.com/Beneficial-AI-Foundation/probegraph) | Call graphs for Rust code that is proven correct, with rust-analyzer. Can be put online by a build server |
| [Rust Call Graph](https://github.com/Jianqoq/rust-call-graph) | Call graph in VS Code, asks rust-analyzer |
| [rustgraph](https://github.com/ZmoleCristian/rustgraph) | Command line, reads with `syn`, made for AI |
| [codemap](https://github.com/hementhu/codemap) | Python only |
| [here-be-dragons](https://github.com/rodrigoguedes09/here-be-dragons) | Your project as a fantasy map, dragons where bugs come back. Fun, not useful |

**RustRover** got call hierarchy for Rust in [version 2026.1](https://blog.jetbrains.com/rust/2026/03/30/whats-new-in-rustrover-2026-1/), and tells a call to a trait apart from a call to one type's own version. [maker] It also made "what does this macro turn into?" one click. So the biggest paid editor thought those two were missing.

**CodeScape:** last change 20 October 2026, version 0.3.0, no stars, no open questions. **blockviz:** last change 17 October 2026, 85 stars. It has a native program too, and colors loops and branches in the code.

---

## The best ideas of all of them

For someone who opens a Rust project for the first time. Which ones to build is in file 15, together with everything else.

| Idea | From | Can Strata look it up? | New for everyone? |
|---|---|---|---|
| Signs for loop, condition and awaited on each step of D | Maintrail | yes, it's in the code | no |
| Which closure can arrive at this call | ruscal | partly: inside your own code | no |
| Colors by where the time goes, or by what a test ran | Blast Radius, dbgflow | yes, when you give it a recording | almost. Nobody does it on a map with the code in it |
| Compare any two versions, structure first | Projections, Iris | yes | no |
| What breaks for people who use this library | Projections | yes, partly | no |
| Helpers that everybody uses become tags | ruscal | yes, just count | no |
| Rings: one step away, two steps | Blast Radius | yes | no |
| First tour: one ordinary use, through the main parts | code-tutor | half: the way yes, the sentences no | yes, without AI |
| "What did the last hour of AI work touch?" | CodeRay, Codiluce | yes: git and saves are enough | almost |

## What we couldn't confirm

- How any of them feels. None was run, and Blast Radius is closed.
- Whether anybody uses the small ones. Zero to a few stars means we can't tell.
- What people think of Blast Radius: we found no discussion we could read.
- We searched GitHub, Hacker News and the web. Not the full list of VS Code extensions, and not r/rust, which didn't come up. There will be tools we missed.
