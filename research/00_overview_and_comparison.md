# Strata next to everything else

About 80 tools, looked up on 24 December 2026, and more on 25 and 26 December. This page is the summary. The proof and the links are in the other files. **What to build next is in [15](15_what_to_build_next.md).**

| File | What's in it |
|---|---|
| [01_desktop_explorers.md](01_desktop_explorers.md) | Sourcetrail, Understand, Visual Studio, JetBrains and other desktop tools |
| [02_canvas_and_zoom.md](02_canvas_and_zoom.md) | code on a canvas, maps you can zoom, code cities |
| [03_rust_tools_and_data.md](03_rust_tools_and_data.md) | Rust tools, and what rust-analyzer can tell us |
| [04_web_and_ai_maps.md](04_web_and_ai_maps.md) | web maps, maps made by AI, guided tours |
| [05_what_helps_people_understand_code.md](05_what_helps_people_understand_code.md) | studies: what helped people, and what didn't |
| [06_how_people_read_rust.md](06_how_people_read_rust.md) | what's hard about reading Rust, and what people ask for |
| [07_how_the_mind_reads_code.md](07_how_the_mind_reads_code.md) | eyes, memory, colors, and code that's too small |
| [08_design_of_zoomable_maps.md](08_design_of_zoomable_maps.md) | what to show at which distance, arrows, colors, movement |
| [09_iris.md](09_iris.md) | Iris, read closely: how it finds links, what's worth taking |
| [10_more_tools.md](10_more_tools.md) | more relatives: Blast Radius, Maintrail, ruscal and others |
| [11a](11a_using_it_on_ripgrep.md), [11b](11b_using_it_on_tokio.md) | 24 hard questions about ripgrep and tokio, answered with Strata and with plain search |
| [12_what_data_is_possible.md](12_what_data_is_possible.md) | what rust-analyzer and the compiler can still tell us, tried and timed |
| [13_what_people_need.md](13_what_people_need.md) | what Rust developers ask for, and new studies on code written by AI |
| [14_changes_learning_ai.md](14_changes_learning_ai.md) | changes over time, learning a project, AI helpers |
| [15_what_to_build_next.md](15_what_to_build_next.md) | **the ranked list**, and what isn't true in Strata today |

**How sure is this?** Nobody ran the other tools. It comes from their source code, their manuals and what users wrote. "?" means we couldn't find out. What we measured ourselves is marked **measured**.

---

## The short version

1. **Strata isn't alone.** CodeScape and blockviz are very close: open source, they read Rust, and they zoom from the whole project down to code. CodeScape does more than Strata in reviewing changes.
2. **What Strata has that no other map we checked has, all together:** real code inside the map, members apart from functions, every use of a member line by line, and links that come from rust-analyzer instead of guesses.
3. **What Strata missed most:** "how do we get here?" (going up), "how does A lead to B?", and "who *changes* this member?". Studies say people ask these all day. It has all three now.
4. **One weak spot of ours was real:** boxes could jump to another column when code grows. **Measured** below. They stay where they are now.
5. **Be honest about maps:** no study we found shows that a zoomable map of a whole project beats a normal editor. What did help was showing the right few things at once.

---

## Strata and its closest relatives

The Strata column is how it is since everything under "Ideas worth taking" was built, 24 December 2026.

| | **Strata** | CodeScape | blockviz | CBM Lens | Sourcetrail | Understand |
|---|---|---|---|---|---|---|
| Reads Rust | **yes** | yes | yes | yes | no | yes, since 2026 |
| Links come from | **rust-analyzer** | own rules; maker says 60–80 % of calls found | own rules | own rules; users report wrong Rust arrows | compiler (Clang, Java's JDT) | own parser |
| One map, zoom down to code | **yes** | yes | yes | map and code side by side | no: one thing and its neighbours | no |
| Members apart from functions | **yes** | yes | yes | ? | only by color | yes |
| Enum variants | **yes** | skipped for Rust | yes | ? | yes | ? |
| Every use of a member | **yes, line by line** | not found | not found | ? | yes | yes |
| Reading apart from changing | **yes** | not found | not found | in its data, for Rust ? | no | **yes** |
| Everything that leads here | **yes**, up to where it starts | **one chain, up to where it starts** | one step | **yes** | **yes** | **yes**, as its own picture |
| Who holds a type, and how | **yes**: owned, shared or borrowed, all the way down | not looked at | not looked at | not looked at | not looked at | not looked at |
| From A to B | **yes**, with the line at each step | not found | not found | **yes** | **yes** | ? |
| Click an arrow, see its lines | **yes** | **yes** | follows the value | ? | **yes** | ? |
| Shows what changed | **old and new lines, what's gone, and what it can affect** | **two versions, removed lines too, sorted by risk, with "I've read this"** | pull requests | ? | no | **two versions** |
| Follows each save | **yes** | a menu item; by itself ? | ? | when git files change | no, a button | ? |
| Own notes on the map | **yes**, and tours and rules | no notes found | no notes found | one document | bookmarks with a comment | ? |
| Lists what nobody uses | **yes**, and what only tests use | **yes**, and who only tests use | ? | ? | ? | **yes** |
| State | ours | alive, new | alive | alive, beta | stopped 2021 | alive, paid |

RustRover and the other JetBrains editors can do much of this too, as lists inside the editor. If it reads and changes apart for Rust, we couldn't find out.

---

## How they're built

| Part | What most of them do | What Strata does | Better or worse? |
|---|---|---|---|
| Finding links | tree-sitter plus own rules. Fast, works on broken code, but guesses | rust-analyzer. Slower, but right | **Better.** The wrong arrows users complain about come from guessing |
| Storing | SQLite (Sourcetrail) or one index file (CodeScape) | nothing stored, one map in memory | fine at our size |
| Placing boxes | layers: who uses is above what's used (CodeScape, Structure101). Or a force layout, where everything pushes everything | own columns, in the order of the file, remembered between saves | Easy to read and it stays put, but position says nothing about who uses whom |
| Drawing | wgpu (CodeScape), plain 2D canvas (blockviz), WebGL, Graphviz pictures | wgpu, a native window. A plain 2D canvas until 26 December | fine either way |
| Opening a box | when its *contents* are readable. Codebase Atlas uses two limits, so it doesn't flicker | the same: when you can read most names in it, with two limits | taken from them |
| Arrows | all of them, faint. Or only the ones that go the wrong way | folders far out, then only for what you clicked | fits what the studies say |
| After a save | read everything again. Few re-read only what changed | rust-analyzer stays open, about 0.4 s (**measured**, it was 3.7 s) | **Better**, but it takes 2.8 GB of memory |
| Text on top | written by an AI, or by hand | by hand, one sentence each | Ours can't make things up. It warns when a note no longer fits |

---

## What we measured ourselves

All on one Rust project, 38 files and about 430 pieces of code, 24 December 2026.

**1. Are the uses of a member complete?** We asked rust-analyzer for every use of every member that has a name, and compared. 1,082 uses. For fields and variants: none missing, none extra.

**2. Can we tell who changes a member?** Yes.

| How the field is used | Times |
|---|---|
| only read | 741 |
| assigned: `self.total = 2` | 56 |
| a method that changes it: `self.items.push(item)` | 62 |
| lent out to be changed: `&mut self.buffer` | 22 |

rust-analyzer's own answer finds only the 56. The other 84 come from two more signals: it marks methods that take `&mut self`, and `&mut` is written in the code. We then searched the 741 reads for calls like `push`, `clear` and `insert`, and found none that were missed.
Not covered: a `Mutex` or `RefCell` changes without `&mut`. For those the honest word is "may change".

**3. Do boxes jump?** We made each third function longer (71 of them, one at a time) and laid the map out again.

| Lines added | Times something jumped to another column |
|---|---|
| 1 | 2 of 71 |
| 3 | 6 of 71 |
| 10 | 33 of 71 |

So small edits are fine and bigger ones are not. In one study, looking for a file that had jumped columns took 8.6 s longer.

**4. Could it follow a save faster?** We kept one rust-analyzer running, changed a file in its memory, and asked about all 38 files again: 0.14 s after a change inside a function, 0.17 s after a new member. That was only the "does this method change it" question, not every link. So it's a good sign, not a promise.

**After building it**, the same things again:

| | Before | Now |
|---|---|---|
| From a save to the new map | 3.7 s | about 0.4 s |
| 10 lines added: a piece jumped to another column | 33 of 71 | 0 of 71 |
| 10 lines added: a file jumped to another column | 23 of 71 | 7 of 71 |
| Uses of fields and variants missing | 0 | 0 |

The paths were checked against a second, simple program: every one of the project's 428 steps up and down, and 856 ways from A to B. None wrong.

---

## Ideas worth taking

**All of these are built now.** **Need** = do people have this problem? **Proof** = did a solution help in a test?

| Idea | From | Need | Proof |
|---|---|---|---|
| **Paths.** Everything that leads here; from A to B; only what ends up changing X | Sourcetrail, CBM Lens, Reacher | high | the best there is: 78 % solved it, 14 % without (12 people, the makers' own tool) |
| **Who changes a member**: changes first, then where it's created, then reads. Solid arrow = changes, dashed = reads | Understand, Visual Studio, Eclipse | high | none, but we know it can be done |
| **What does my change affect?** Start from all changed functions and go up | Understand Anything, CodeScape | high | weak |
| **Show removed code**, and the old text next to the new | CodeScape, CodeBoarding, Zoomout | high | weak |
| **Keep the map still** after a save: only move what must move | Relo, CodeCharta | medium | medium |
| **Keep a few functions on screen** while you go on. A way forward, not only back | Code Bubbles, Patchworks | high | mixed: one test found no difference |
| **Search in the code text**, and mark all hits on the map | Sourcetrail, Code Search | medium | weak, but cheap |
| **Open this line in my editor** | almost everyone | medium | weak, but cheap |
| **Click an arrow** to see the lines behind it | Sourcetrail, CodeScape, Nx | medium | none |
| **Two limits for opening a box**, and look at the contents instead of the box | Codebase Atlas, Zoom-in architecture | low | none, but cheap |
| **Tours**: a small text file with steps. Each has a sentence, where to fly and what to light up | Ilograph, LikeC4 | medium | none |
| **A list of what nobody uses**, and what only tests use | CodeScape, Understand | low | none, but cheap: we have the data |
| **Rules**: "utils may not use app". A broken rule is drawn in red | dependency-cruiser, CodeCharta | medium | none |
| **Notes on types and functions**, not only on files | the studies | high: "why is it like this?" is the top question | none |

---

## The second round: how it feels to read

Someone who had never seen that project answered ten questions with Strata, and someone else looked only at the design. Files
06, 07 and 08 gave the studies. What changed because of that:

| What was wrong | What it is now | Why, and how sure |
|---|---|---|
| U, D and W lit up files, not functions. You couldn't read the way | a strip next to the map: one card per step, with the line that leads to the next | comparing by flying made many more mistakes than side by side (20 people). The strip itself: never tested |
| Code appeared at 6 pixels: almost readable | its shape, with the name, what it takes, what it's for and what it calls. Real code from 9.5 pixels | almost readable was the slowest, and people still liked it best (12 people). The 9.5 is our guess |
| Nothing said who owns what | "Held by", "Borrowed by", and everything inside a type as one tree | asked for at rust-analyzer. The newcomer couldn't answer it in Strata or in an editor |
| `&self` and `&mut self` looked the same | functions in groups, an orange dot, orange `&mut` | `&mut` helps while it's rare (10 people) |
| "`&self` only looks" isn't always true | a group of its own when a Cell, a Mutex and so on is behind it | 13 of 170 real bugs were this kind |
| A folder didn't say what the others can use | "What it shows the others" | `pub` alone doesn't say it: you must look at every folder above it |
| Arrows left the screen without a name. **Measured:** 83 % of them | the name at the edge. Click it | names at the edge: our idea, close to things that were tested |
| Names that step back were nearly invisible | half as strong, not a third | **measured** contrast, about 2:1 before |
| Constants and functions looked the same to some people with color blindness | constants are pink | simulated only |
| Long flights took 0.75 s | at most 0.48 s | 0.5 s was as good as 2 s, and jumping was much worse (12 people) |
| Coming back, you started from nothing | "Where you were" | the next place is mostly a recent one (3 studies) |
| Nothing said where it can crash | "Where it can crash", and on each function | the newcomer's question. No study |

Not built: drawing lifetimes, a minimap, bundled arrows, moving dashes, layers for the whole map, when a Mutex lets go
(rust-analyzer has a hint for it, but it's wrong when somebody lets go early), marks for async and macros (now in 15).

---

## The third round: hard questions

A program, not a person, answered 24 questions about ripgrep and tokio, once with Strata and once with plain search. More in 11a and 11b.

| | Plain search better | Strata better | Draw |
|---|---|---|---|
| ripgrep | 6 | 3 | 3 |
| tokio | 7 | 3 | 2 |

The count is too kind to plain search: a program reads 200 lines at once and never gets lost. Still, it showed where Strata stops:
at closures, macros, `.await` and functions kept in a member. And it found eleven things Strata said that weren't true. Those are repaired now, see part 2 of 15.

What this changes on this page:
- "Links come from rust-analyzer" is right, but Strata sometimes *reads them wrongly*: it takes the name of a function for a call.
- "In a Mutex the honest word is *may change*": Strata doesn't always say it. Its list of such methods is too short.
- One setting makes tokio open in 11 s instead of 28. **Measured**, not built.

---

## Mistakes to avoid

1. **Everything at once.** The complaint we saw most. Sourcetrail built one big picture first and threw it away.
2. **A nice picture without a job.** CodeViz found that people took a screenshot and left. Every part should answer a question you really have.
3. **Making you arrange boxes.** People lost minutes on it, and it's the main complaint about Haystack.
4. **Guessing and not saying so.** Matching by name, or letting an AI draw arrows. If we don't know, we say so.
5. **Boxes that move** when nothing important changed.
6. **Leaving members out.** People left Debugger Canvas to go look at their fields. That one is done.
7. **Trying to replace the editor.** Those who did gave it up. Sitting next to it works better.
8. **Too many languages and platforms.** That, new jobs and lost interest ended Sourcetrail, in its makers' own words. One language is an advantage.

**Not worth building**, says the evidence: 3D and cities, all arrows at once, a minimap, a matrix, charts about code size.

---

## Still open

- How the other tools feel. Nobody ran them. CodeScape and blockviz are worth ten minutes with your own hands.
- How many of CodeScape's and blockviz's links are right.
- If the strip is really faster than the map alone. Nobody tested that anywhere.
- What to do with `pub` that nobody outside uses.
- If the paths help. The proof for them comes from the makers of another tool.
- If Strata really helps you find things faster. Only using it can tell.
