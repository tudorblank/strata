# What helps people understand code: the evidence

Notes from studies, collected on 24 December 2026. The question: which ideas in Strata are backed by studies, and what should come next?

**How to read this**

- Numbers come from the paper itself, unless a line says "abstract only" or "second-hand" (read in another paper).
- "Not confirmed" means I could not open the source, or could not find the number in it.
- "p" is the chance of seeing a difference this big by luck. Below .05 is usually called a real difference.
- Trust grades. **High**: several independent studies agree, professionals included. **Medium**: one decent experiment, or a few small ones. **Low**: opinions, very few people, or abstract only.
- "What Strata does today" comes from reading its source on 24 December 2026. I did not run it.

## The short version

1. The hardest daily question is "if I change this, what happens?", and its cousin "how does the program get here?". Strata answers half of it: downstream (what this sets off), unfiltered. It has no upstream view (everything that can lead here) and no "path from A to B".
2. People lose a lot of time going back to code they already saw. Seeing several functions at once helped in most tests. Strata shows one place at a time.
3. "Who **changes** this value?" is a real and slow question. Strata lists every use of a member, but does not say which ones write to it.
4. No study I found shows that a zoomable map of a whole project beats a normal editor for understanding code. The one direct test of a code canvas against tabs found no significant difference. The map is a reasonable bet, not a proven one.
5. 3D cities, matrix views, fisheye zoom and "show every arrow" are not worth building here.

**The big caveat.** Most studies used students, short sessions, code the people had never seen, and a tool made by the authors. Almost nothing studies one developer keeping up with their own growing project for months. That is exactly the Strata case.

---

## 1. What do programmers ask while understanding code?

### Takeaway

Small questions ("where is this defined?") are well served by tools. Big ones ("why is it like this?", "what will this change break?") are not. The person has to glue many small answers together, and loses track.

### Findings

**44 kinds of questions** ([Sillito, Murphy, De Volder 2006](https://people.cs.ubc.ca/~murphy/papers/other/asking-answering-fse06.pdf)). Watched 9 graduate students on new code (12 sessions) and 16 professionals on their own code (15 sessions). Four groups: find a starting point, build on it, understand a connected group, understand several groups together. Seen in the most sessions:

| Question | Sessions |
|---|---|
| Where is this method called, or this type referenced? | 12 |
| What does the declaration look like? | 9 |
| What are the arguments? | 9 |
| What will be the direct impact of this change? | 9 |
| What are the parts of this type? | 8 |
| Where is this variable or data structure accessed? | 8 |
| How are instances of this created and put together? | 8 |
| What is the difference between these similar parts? | 8 |
| What will be the total impact of this change? | 7 (6 were professionals) |
| Why isn't control reaching this point? | 5 |

- Professionals on familiar code asked 52% of the "several groups" questions, but only 25% of the "find a starting point" ones ([same paper](https://people.cs.ubc.ca/~murphy/papers/other/asking-answering-fse06.pdf)). For someone who knows their code, finding things matters less and "how do these fit together" matters more.
- Weakness: small, 2006 tools, counts sessions and not how often per hour.

**Hard questions, in developers' own words** ([LaToza, Myers 2010](https://people.cs.gmu.edu/~tlatoza/papers/plateau2010.pdf)). 179 Microsoft developers wrote 371 hard questions. Counts per topic: why the code is this way 42, intent and implementation 32, debugging 26, refactoring 25, history 23, implications of a change 21, testing 20, control flow 19, contracts (what must always be true) 17, data flow 14, location 13, architecture 11. The authors say they knew of no tool that shows where data a variable refers to may be modified. Weakness: one company, from memory, and an earlier part of the survey was about control flow, which may have pushed answers that way.

**At work** ([Ko, DeLine, Venolia 2007](https://faculty.washington.edu/ajko/papers/Ko2007InformationNeeds.pdf)). 17 Microsoft developers, watched for about 90 minutes each. Questions about design ("what is this for", "why was it built this way", "what does this change imply") were often put off, or needed a coworker. Exact counts not confirmed (digits were lost in the text I could read).

**78 questions tools don't answer** ([Fritz, Murphy 2010, abstract only](https://bibtex.github.io/ICSE-2010-FritzM.html); [the list](https://www.cs.ubc.ca/~fritz/papers/icse10_infofrag_allQuestions.pdf)). From interviews with 11 professionals. Many are about teams ("who is working on what"), so they don't apply to one developer. The ones that do: "what is the evolution of the code?", "what changes have been made and why?". 18 professionals then tried 8 of the questions on a prototype: 94% answered, 2.3 minutes on average. There was no comparison group.

**Experts talk in ideas, not lines** ([LaToza and others 2007, abstract only](https://people.cs.gmu.edu/~tlatoza/papers/fse2007.pdf)). 13 developers, 3 hours, 54,000 lines. The 3 experts described code as concepts ("caching"), skipped methods that didn't matter, and fixed causes. Novices fixed symptoms. Only 3 experts, so a hint and not proof.

### What it means for Strata

- Strata already covers most of the small, frequent questions.
- The one-sentence notes per folder and file are the only place where intent lives. That is the topic with the most hard questions.
- For someone's own code, the weak spots to fix are impact, "how do we get here", state changes, and history.

### Gaps

No study I found ranks these questions for one person working alone on their own project.

---

## 2. Navigation: time, getting lost, canvases

### Takeaway

Moving around costs a lot, and most of it is going **back**. Showing several functions together helped in most tests, mainly small ones with students. A canvas you must tidy by hand costs time too.

### Findings: how much time

- **Best data on real work** ([Xia and others 2018](https://xin-xia.github.io/publication/TSE17.pdf)). 78 professionals, 7 projects, 3,148 hours logged: 57.62% understanding, 23.96% navigating, 5.02% editing, 13.40% other. Weakness: the split is worked out from mouse and keyboard logs.
- **Lab** ([Ko and others 2006](https://faculty.washington.edu/ajko/papers/Ko2006SeekRelateCollect.pdf)). 10 people, all students, about 500 lines of Java, 70 minutes: 35% of the time went to the mechanics of navigation. They lost their place as tabs got reused.
- **Looking back at it** ([Ko 2025](https://faculty.washington.edu/ajko/papers/Ko2025SeekRetrospective.pdf)). People gather a fuzzy "working set" (the handful of pieces they are juggling). Editors still support going back to it poorly. This is an essay, not a test.
- **Going back dominates** ([Henley and others 2017](https://austinhenley.com/pubs/Henley2017CHI_CodeEditors.pdf)). They cite earlier work where 82% to 95% of moves went to methods already visited.
- **Guessing wrong is normal** ([Piorkowski and others 2016, abstract only](https://digitalcommons.memphis.edu/facpubs/2831)). This is "information foraging": people follow the scent of names, like an animal looking for food. Over 50% of moves gave less than people expected, and nearly 40% cost more than expected. So a cheap look before jumping makes sense.

### Findings: showing things together

- **Code Bubbles** ([Bragdon and others 2010](https://www.eecs.ucf.edu/~jjl/pubs/p2503-bragdon.pdf)). Each function in its own small box on a canvas. 20 students, against Eclipse, 2 bug tasks, 2,658 lines.
  - Both tasks together: 33.2% faster (p=.001). The second task alone: no significant difference (p=.164).
  - Navigating: 3.5 against 11.6 minutes. Moves back to code already seen: 37.6% against 75.9%.
  - Saved navigation explains only 33.9% of the gain. The authors guess the rest comes from not having to remember code that is still on screen.
  - Zoom was switched off in the test, so this is **not** evidence for zooming.
- **Patchworks** ([Henley, Fleming 2014](https://austinhenley.com/pubs/Henley2014CHI_Patchworks.pdf)). A fixed grid of code pieces. 15 students, 98,718 lines, against Eclipse and Code Bubbles. Navigation in Eclipse took about twice as long as in Patchworks (p<.01). Patchworks had less than half the navigation mistakes of either. On the free canvas, one person spent an extra 16 minutes moving bubbles around, 270 moves. The tasks were artificial and code search was not allowed.
- **Patchworks with professionals** ([Henley and others 2017](https://austinhenley.com/pubs/Henley2017CHI_CodeEditors.pdf)). 32 professional LabVIEW programmers: fewer clicks per move, more code side by side, fewer navigation mistakes than with tabs. LabVIEW is a visual language, so it may not carry over to text.
- **No difference found** ([Bouraffa, Fuhrmann, Maalej 2023](https://arxiv.org/pdf/2304.09301)). 20 developers, canvas against tabs, 3 understanding tasks: 48.94 against 58.97 minutes (p=.28), and slightly **lower** accuracy with the canvas (0.56 against 0.63 for files). Nothing significant. With 10 people per group it could have missed a real effect.
- **Debugger Canvas, a real product** ([DeLine and others 2012](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/p1064-213-deline.pdf)). 99 survey answers, 72 had used it, 53 still did. In 11 interviews, 9 found it useful in some situations: long call paths (6), large or unfamiliar code (5). Not worth it for small tasks. People went back to the file view when they needed fields or class definitions. The authors conclude it works best as a mode next to the normal editor. The people who answered chose to, so expect a rosy picture.
- **SHriMP, the closest ancestor of Strata** ([Storey, Wong, Müller](https://www.st.cs.uni-saarland.de/edu/empirical-se/2006/PDFs/storey98.pdf)). Zoomable nested boxes with the code inside. 30 students, 3 tools, watched rather than measured. Good: easy to switch between the big picture and the code, people looked at the neighbours along the way, and visited boxes became landmarks. Bad: **no text search, and it hurt them**.
- **Callers and callees always beside the code** ([Karrer and others 2011](https://almeida.informatik.rwth-aachen.de/publications/karrer2011b.pdf); [Krämer and others 2013](https://almeida.informatik.rwth-aachen.de/publications/kraemer2013a.pdf)).
  - 2013: 33 people (31 students, 2 professionals), 80,000 lines, 4 tools. All three call graph tools raised success (p=.015).
  - Only the two that **always** show the direct neighbours, or one path, were faster than the plain editor (p=.038 and p=.020). The classic call tree, which you must open and unfold, was not (p=.662).
  - 2011: 16 people, faster on 3 of 4 subtasks. The 2013 paper reuses data from earlier studies, so don't count them as two separate proofs.

### What it means for Strata

- The side panel that fills itself with "calls" and "called by" is close to the design that won in 2013. Keep it instant and automatic.
- Backspace fits the "mostly going back" finding. Missing: a way forward, marks on what you visited, and **two or more functions on screen together**.
- If pinned pieces come, place them automatically. Don't make people tidy.

### Gaps

No test of zooming and flying against jumping, for code.

---

## 3. Call graphs and "can this lead to that?"

### Takeaway

This has the best evidence of all the topics. A **reachability question** means searching along call paths for something: "what does this end up writing to?", "how can we get here?". They are frequent, slow, cause bugs, and don't get easier with experience. A tool that searches paths and shows only the matching ones helped a lot in one small test.

### Findings

**The need** ([LaToza, Myers 2010](https://memphis-cs.github.io/comp-7085-8085-2012-fall/papers/LaToza2010ICSE.pdf)), three studies in one paper:

- Lab, 13 developers: half of all changes had a bug. Half of those (8) came from a reachability question. In 75% of those cases it was a wrong assumption nobody checked, not a question asked out loud.
- What they missed was on average 1.75 calls away going up (callers), and 3.5 calls away going down.
- Survey, 460 Microsoft developers: asked more than 9 times a day. 82% found at least one of the 12 questions at least somewhat hard. Experience, or knowing the codebase, did not make them easier.
- Hardest: "What are the implications of this change?" (over 60% say hard). Easiest: "How are instances created?" (16%).
- Field, 17 developers: 9 of the 10 longest investigations were a reachability question. The longest: "How is this data structure being mutated in this code?", 83 minutes.

**The fix** ([Reacher, LaToza, Myers 2011](https://people.cs.gmu.edu/~tlatoza/papers/vlhcc2011.pdf)). You pick a function, search up or down for a target, and see **only the paths that connect them**. The target can be a function or a write to a field. 12 students and staff, 55,000 lines, 6 tasks:

- Success 78% against 14% with Eclipse. Time 7.2 against 11.1 minutes.
- Failures came from overlapping arrows and missed icons. One person asked to highlight the path back to the start.
- Weakness: made by the authors, and the tasks were exactly what the tool is for. The size of the gain is surely flattering.

**Newer, similar** ([Yoo, Murphy 2023](https://homes.cs.washington.edu/~jmsy/pubs/breaking-the-bento-box-icsme2023.pdf)).

- 72 developers rated questions from 1 to 5: "did I introduce unwanted changes?" 4.12, "what does control flow look like between two places?" 4.08, "where does this value come from?" 4.03, "which parts are **modified** downstream?" 3.76, "which parts are **accessed** downstream?" 3.24.
- 20 developers tried a hover window with a data flow tree next to the code, against IntelliJ. Across files: score 4.1 against 0.8 (p=.04). Within one file: 4.6 against 4.1, no real difference. Fewer jumps around the editor.
- Weakness: 2 tasks, 10 people per group.

### What it means for Strata

- "Show everything it sets off" is the right idea, but only the raw half. It goes one way, up to 30 steps, with no filter. In a big graph that lights up too much.
- Direction matters. Upstream answers are close (under 2 calls), so even 2 or 3 steps up would cover many cases. Downstream surprises are deeper.
- A map built from code shows every path that **could** happen, including some that never do. Say so in the interface.

### Gaps

Nobody has tested lighting up a full path set on a map against a filtered list of paths.

---

## 4. Software cities, 3D, maps, spatial memory

### Takeaway

Cities do well on "which parts are big or messy" questions, and not on reading code. Remembering where things are is real and useful, but only if things stay put.

### Findings

- **CodeCity** ([Wettel, Lanza, Robbes 2011](https://wettel.github.io/download/Wettel11a-icse.pdf)). Classes as buildings, packages as districts. 41 people analysed (20 from industry), against Eclipse with a spreadsheet of numbers: 24.26% more correct, 12.01% less time (p=.043). It won on overview tasks, such as how widely a change would spread. It was **not** better on precise tasks.
- **Repeat, with virtual reality** ([Romano and others 2019](https://www.inf.usi.ch/faculty/lanza/PUBS/J/Roma2019a.pdf)). 42 students. Score: Eclipse 4.75, city on screen 6.18, city in VR 5.79. Time: 43.4, 38.2, 27.3 minutes. Same kind of tasks, group sizes uneven (12 to 17).
- **City in VR against city on screen** ([Moreno-Lumbreras and others 2022, abstract only for results](https://susi.usi.ch/documents/329624/files/Minelli_Lanza_2022_Elsevier_IST.pdf)). 24 and 26 people. VR was much faster, about as correct. No comparison with a normal editor.
- **A flat map of code** ([Kuhn, Erni, Nierstrasz 2010](https://arxiv.org/pdf/1007.4303)). 7 people, 90 minutes. The map was good for seeing **how many** search hits or callers there are and **how spread out**. It was rarely used to go back to places. Placing files by similar words was "surprising and often confusing"; the authors say to base the layout on the code's structure. People ignored hints that appeared too slowly.
- **Small pictures of files** ([Thumbview 2026](https://cs.uwaterloo.ca/~dvogel/gi2026/papers/1050b.pdf)). 24 current and former students finding files again: 3.55 against 4.94 seconds, 4.38 against 5.86, 4.96 against 5.65 (map against normal editor). Search was needed in 32.5% of tries, against 64%.
  - **What if things move?** 20 people. A file that slid down in its column cost +0.90 seconds. One that **jumped to the next column cost +8.57 seconds**. The cost was almost gone after a couple of visits.
  - The authors leave free space so small edits don't push things around.
  - Weakness: finding files, not understanding them. The text and the table don't agree on how many of the move effects were significant.
- **Older version of that idea** ([Code Thumbnails 2006](https://www.microsoft.com/en-us/research/publication/code-thumbnails-using-spatial-memory-to-navigate-source-code/)). 11 experienced developers. In a memory test, finding files took 5.7 seconds with the pictures and 18.9 without. No comparison tool.
- **Does keeping the layout stable help with graphs in general?** Mixed. [One study](https://rd.springer.com/chapter/10.1007/978-3-642-36763-2_42) reports faster work and fewer errors with stable layouts, [another](https://pubmed.ncbi.nlm.nih.gov/20498503/) found little influence. I only saw abstracts and search snippets of these.

### What it means for Strata

- The layout follows the folder structure. Good, that is what the evidence prefers.
- **A risk in the code that day** (solved since, see [00](00_overview_and_comparison.md)): after every save, `pack()` picked the best column height again. One longer function can push boxes into another column, which is the expensive kind of move. `placeFolders()` can also move a whole folder to another row when a new use appears.
- Showing where hits land on the map is one of the few things maps are proven good at.

### Gaps

No study follows people using the same map for weeks.

---

## 5. Zoom, overview, and how big a graph can be

### Takeaway

Zoom is not better or worse by itself. Smooth movement helps people stay oriented. Arrow diagrams get hard to follow somewhere between 20 and 100 boxes, depending on how many arrows there are.

### Findings: zoom

[Cockburn, Karlson, Bederson 2008](https://www.microsoft.com/en-us/research/wp-content/uploads/2008/01/cockburn-ComputingSurveys09.pdf) reviewed many experiments:

- No clear winner. It depends on the task.
- Animated zoom helps people build a picture of the space. There is no evidence that it makes them faster.
- Fisheye (the middle is big, the edges squeezed) makes it harder to judge positions and hit targets.
- An extra small overview map: people like it, but in one study with semantic zoom (showing different detail at each zoom level) it made them slower, and they remembered places **worse**.
- Showing all pages at fixed places beat other ways of moving around, above all when going back to a page.

### Findings: size of the graph

Node-link means boxes and arrows. Matrix means a table with a mark where two things are connected.

- **Ghoniem, Fekete, Castagliola 2004** ([second-hand, from a talk by one author](https://mozart.diei.unipg.it/gd/gd2014/data/uploads/gd2014-fekete-keynote.pdf)). Random graphs of 20, 50 and 100 nodes. Boxes and arrows win when small and sparse, around 20. Above that, or when dense, the matrix wins, **except for following a path**. I could not open the paper, so the number of people is not confirmed.
- **It depends on density** ([Ren and others 2019](https://par.nsf.gov/servlets/purl/10146467)). 600 people online, sparse networks (20 nodes with 19 links, 50 with 71). Boxes and arrows were faster and more accurate at **both** sizes. The gap shrank at 50.
- **Where it breaks** ([Yoghourdjian and others 2020](https://arxiv.org/pdf/2008.07944)). 22 people looking for the shortest path, 25 to 175 nodes. Big trouble above 50 nodes when dense (over half the answers wrong at 6 links per node), and above 100 even when sparse. People gave up.
- **Little is known beyond that** ([survey of 152 studies](https://arxiv.org/pdf/1809.00270)). 121 of them used at most 100 nodes.

### Findings: bundled arrows

Edge bundling pulls arrows that go the same way into one thick strand, like a cable.

- **Holten 2006** ([abstract only](https://research.tue.nl/nl/publications/hierarchical-edge-bundles-visualization-of-adjacency-relations-in/)): only an informal evaluation. How many people: not confirmed.
- **Bundles against plain arrows on call graphs** ([Telea and others 2009](https://drops.dagstuhl.de/entities/document/10.4230/DagSemProc.09211.4)). 5 people. They preferred bundles beyond a few hundred nodes. Following **one** path was easier with plain arrows. The authors noticed people were 3 to 5 times faster with bundles, but "not rigorously timed". They also make the tool.
- **Bundled view plus a timeline of a real run** ([Cornelissen, Zaidman, van Deursen 2011](https://azaidman.github.io/publications/cornelissenTSE2010.pdf)). 34 people, mostly academics: 22% less time and 43% more correct than Eclipse alone. The effect of bundles can't be separated from the effect of having recorded a run.

### What it means for Strata

- The project has about 10 folders. Folder boxes with arrows are well inside the safe size.
- Hundreds of functions are far outside it. So keep the current rule: function arrows only for what is selected.
- When "everything it sets off" lights up more than about 50 boxes, offer a filter or a list.

### Gaps

No controlled study I found tests semantic zoom on source code.

---

## 6. Members, data flow, slicing, class diagrams

### Takeaway

"Who changes this?" is well documented as a need. That a read/write view helps is likely, but not tested on its own.

### Findings: state and data flow

- "Where is this variable or data structure being accessed?" came up in 8 sessions, "What data is being modified in this code?" in 2 ([Sillito 2006](https://people.cs.ubc.ca/~murphy/papers/other/asking-answering-fse06.pdf)).
- The longest investigation seen in the field (83 minutes) was about finding the **writes** to one structure ([LaToza, Myers 2010](https://memphis-cs.github.io/comp-7085-8085-2012-fall/papers/LaToza2010ICSE.pdf)).
- Developers rate "modified downstream" (3.76) above "accessed downstream" (3.24) ([Yoo, Murphy 2023](https://homes.cs.washington.edu/~jmsy/pubs/breaking-the-bento-box-icsme2023.pdf)).
- A picture of one class, with its methods in layers and lines to the fields they touch: 11 researchers and students found it useful for classes they didn't know ([Class Blueprint 2005](https://scg.unibe.ch/assets/archive/papers/Duca05bTSEClassBlueprint.pdf)). No comparison, so opinion only.

### Findings: slicing

A **slice** keeps only the lines that can affect one value.

- 17 students debugging: only 4 worked in slices by themselves, and those 4 understood the program better ([Francel, Rugaber](https://sites.cc.gatech.edu/reverse/repository/slicing.pdf)). Maybe better programmers slice, rather than slicing making them better.
- 34 students with a tool that ranks suspicious lines: it helped only the stronger ones, only on the easier task. People don't walk down a ranked list ([Parnin, Orso 2011](https://huang.isis.vanderbilt.edu/cs8395/paper/faultloc-not-help.pdf)).
- Ko's retrospective says people gather a rough set of related pieces, not exact slices ([Ko 2025](https://faculty.washington.edu/ajko/papers/Ko2025SeekRetrospective.pdf)).

### Findings: class diagrams (UML)

- Students in two cities. On the most complex task, 89% correct with diagrams against 46% without (Oslo group). No time saved overall, and keeping diagrams up to date costs work ([Arisholm and others](https://web-backend.simula.no/sites/default/files/publications/Arisholm.2005.2.pdf)).
- 12 experiments put together, 333 observations: diagrams close to the code help. Early diagrams about the problem make understanding **worse** and slower ([Scanniello and others 2018, abstract only](https://link.springer.com/article/10.1007/s10664-017-9591-4)).
- 53 master's students: more detail gave more correct and faster answers ([Nugroho 2009, second-hand](https://scholarlypublications.universiteitleiden.nl/access/item%3A2973455/view)).
- Studies about the **layout** of class diagrams: I did not search for them. Not confirmed either way.

### What it means for Strata

- The members / functions split and the member use list match what people ask.
- Missing: mark each use as **reads**, **changes** or **creates**. Rust makes part of this visible in the text (`&mut`, `=`, `+=`, `Type { .. }`), but a changing method call like `list.push(x)` needs the function's signature. When unsure, say "maybe changes".
- Strata draws from the code itself, so it avoids the main cost of UML: diagrams that go stale.

### Gaps

No controlled study of marking reads and writes of a field.

---

## 7. Changes over time

### Takeaway

People care most about **why** something changed and **what it may break**. Showing where it changed is the easy part.

### Findings

- **How developers use history** ([Codoban and others 2015](https://www.cs.kent.edu/~jmaletic/cs63902/Papers/codoban15.pdf)). 14 interviews and 217 survey answers. 85% find it important, 61% need it several times a day.
  - Problems: unhelpful commit messages 66%, several unrelated changes in one commit 54%, too much information 47%, diffs hard to read 31%.
  - History starts with the changes you have **not** committed yet, and tools mostly ignore those.
- **Understanding a change** ([Tao and others 2012](https://www.cse.ust.hk/%7Ehunkim/papers/tao-fse2012.pdf)). About 180 Microsoft engineers. "What is the reason for this change?" is among the most important. "Does this break any code elsewhere?" is both very important and the second hardest to answer.
- "Did I introduce any unwanted changes?" got the highest score of all questions, 4.12 of 5 ([Yoo, Murphy 2023](https://homes.cs.washington.edu/~jmsy/pubs/breaking-the-bento-box-icsme2023.pdf)).
- **Splitting a change by topic** ([di Biase and others 2019](https://arxiv.org/pdf/1805.10978)). 28 professionals and graduate students, half got one mixed change, half got it split in two. Wrong alarms: 1 against 6 in total (p=.03). Real defects found: 17 against 20, no real difference. No better understanding of the reason.
- **Changes drawn as a graph** ([ReviewVis 2023, abstract only](https://www.zora.uzh.ch/entities/publication/7e55e778-46a1-4a5c-8aca-b776ce1523dd/full)). 9 professionals plus surveys. They liked it. No measured gain.
- **A map while an AI agent writes the code** ([Vibe-GUIDE 2026, preprint](https://arxiv.org/pdf/2609.23859)). 16 developers, 8 with a module graph and chat, 8 with chat only. Total understanding was about the same (median 6.0 against 5.5 of 16). *Correction, 26 December: the differences below may be luck, see [13](13_what_people_need.md).* The graph group knew the **relationships** better (37 against 27 of 44 points), but **where things are in the code** worse (7 against 17). Very small and not yet peer reviewed, but it is the closest test to "a map of a project that keeps changing".

### What it means for Strata

- Glowing lines, uncommitted first, is the right starting point.
- Missing: the old text, who depends on the changed code, and the commit message.
- The Vibe-GUIDE result is a warning: a map can teach how parts connect and still leave you unsure where the code is. Having the real code inside the map may fix that. Untested.

### Gaps

No study of glowing lines, or of playing back a project's history, for understanding.

---

## 8. Why these tools mostly don't get used

### Takeaway

Seldom because the picture is bad. Mostly because the tool is somewhere else, slow, needs setup, answers a question nobody has, or its maker stops.

### Findings

- 28 professionals in 7 companies, watched at work: **nobody** used a visualization tool to understand code ([Roehm and others 2012](https://memphis-cs.github.io/comp-7085-8085-2012-fall/papers/Roehm2012ICSE.pdf)).
- Of 181 papers proposing such tools, 62% had no real evaluation. Only 7% were case studies with professionals on real systems ([Merino and others 2018](https://scg.unibe.ch/archive/papers/Meri18a.pdf)).
- A long-time maker's opinion: tools are out of touch with real work. They must work on your project at once, and give back more than they cost ([Reiss 2005](https://cs.brown.edu/~spr/papers/svparadox.pdf)).
- Makers of over 20 such tools name poor scaling, long learning curves and weak links to the normal tools as the reasons for low use. Over half of their code went into handling data quickly ([Reniers, Telea and others](https://webspace.science.uu.nl/~telea001/uploads/PAPERS/SCP12/paper.pdf)).
- Debugger Canvas: of 27 reasons to stop using it, 14 were bugs, speed or platform, 6 were "I didn't find the feature", 7 were usefulness ([DeLine and others 2012](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/p1064-213-deline.pdf)).
- Sourcetrail, a loved code map, ended because of many platforms and languages, heavy upkeep, and makers who moved on ([their post](https://web.archive.org/web/20211115131149/https://www.sourcetrail.com/blog/discontinue_sourcetrail/)).

### What it means for Strata

- In its favour: one language, no setup beyond rust-analyzer, updates on save, made for one real user.
- Against it: it is a separate window. There is no "open this line in my editor".

---

## Table: the studies

Pro = professional developers. Stud = students. "Own tool" = the authors tested what they built.

| Study | People | Compared | Result | Trust |
|---|---|---|---|---|
| [Sillito 2006](https://people.cs.ubc.ca/~murphy/papers/other/asking-answering-fse06.pdf) | 9 stud, 16 pro | nothing (watched) | 44 question kinds; "where is it called" most seen | Medium. Small, 2006 tools |
| [LaToza 2010, hard questions](https://people.cs.gmu.edu/~tlatoza/papers/plateau2010.pdf) | 179 pro | nothing (survey) | "why is it like this" on top, 42 of 371 | Medium. One company |
| [LaToza 2010, reachability](https://memphis-cs.github.io/comp-7085-8085-2012-fall/papers/LaToza2010ICSE.pdf) | 13 lab, 460 survey, 17 field | nothing | over 9 a day; 9 of 10 longest investigations | **High** for the need. Three methods agree |
| [Reacher 2011](https://people.cs.gmu.edu/~tlatoza/papers/vlhcc2011.pdf) | 12 stud and staff | path search / Eclipse | 78% / 14% success; 7.2 / 11.1 min | Medium. Own tool, tasks fit it |
| [Yoo 2023](https://homes.cs.washington.edu/~jmsy/pubs/breaking-the-bento-box-icsme2023.pdf) | 72 survey, 20 developers | hover data flow / IntelliJ | across files 4.1 / 0.8; one file: same | Medium. Own tool, 2 tasks |
| [Krämer 2013](https://almeida.informatik.rwth-aachen.de/publications/kraemer2013a.pdf) | 31 stud, 2 pro | 3 call graph tools / plain editor | all: more success; only always-visible ones: faster | Medium. Two are own tools |
| [Xia 2018](https://xin-xia.github.io/publication/TSE17.pdf) | 78 pro | nothing (3,148 h logged) | 58% understanding, 24% navigating | **High** |
| [Ko 2006](https://faculty.washington.edu/ajko/papers/Ko2006SeekRelateCollect.pdf) | 10 stud | nothing | 35% of time on moving around | Medium. Tiny program |
| [Code Bubbles 2010](https://www.eecs.ucf.edu/~jjl/pubs/p2503-bragdon.pdf) | 20 stud | bubbles / Eclipse | 33.2% faster together; 1 of 2 tasks significant alone | Medium. Own tool |
| [Patchworks 2014](https://austinhenley.com/pubs/Henley2014CHI_Patchworks.pdf) | 15 stud | grid / bubbles / Eclipse | Eclipse about 2x slower to navigate than the grid | Medium. Own tool, artificial |
| [Patchworks 2017](https://austinhenley.com/pubs/Henley2017CHI_CodeEditors.pdf) | 32 pro | grid / tabs | fewer clicks, fewer mistakes | Medium. Visual language, own tool |
| [Bouraffa 2023](https://arxiv.org/pdf/2304.09301) | 20 developers | canvas / tabs | **no significant difference** | Medium. Too small to rule an effect out |
| [Debugger Canvas 2012](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/p1064-213-deline.pdf) | 99 answers, 11 interviews | nothing | useful for long paths, not small tasks | Medium. Real use, self-selected |
| [SHriMP study](https://www.st.cs.uni-saarland.de/edu/empirical-se/2006/PDFs/storey98.pdf) | 30 stud | 3 tools (watched) | zoom good, missing search bad | Low. Old, few numbers |
| [CodeCity 2011](https://wettel.github.io/download/Wettel11a-icse.pdf) | 41, 20 from industry | 3D city / Eclipse and spreadsheet | 24% more correct, 12% faster, overview tasks | Medium. Own tool, weak rival |
| [Romano 2019](https://www.inf.usi.ch/faculty/lanza/PUBS/J/Roma2019a.pdf) | 42 stud | Eclipse / city / VR city | scores 4.75 / 6.18 / 5.79 | Medium. Students, same task type |
| [Kuhn 2010](https://arxiv.org/pdf/1007.4303) | 7 | nothing | map good for spread of hits, not for going back | Low. 7 people |
| [Thumbview 2026](https://cs.uwaterloo.ca/~dvogel/gi2026/papers/1050b.pdf) | 24 current and former stud, then 20 | thumbnails / normal editor | about 0.7 to 1.5 s faster; moved column: +8.57 s | Medium. Finding, not understanding |
| [Ren 2019](https://par.nsf.gov/servlets/purl/10146467) | 600 online | arrows / matrix | arrows win at 20 and 50 sparse nodes | **High** for small sparse graphs |
| [Yoghourdjian 2020](https://arxiv.org/pdf/2008.07944) | 22 | 25 to 175 nodes | breaks above 50 dense, 100 sparse | Medium |
| [Telea 2009](https://drops.dagstuhl.de/entities/document/10.4230/DagSemProc.09211.4) | 5 | bundles / arrows | bundles liked past a few hundred nodes | Low |
| [Cornelissen 2011](https://azaidman.github.io/publications/cornelissenTSE2010.pdf) | 34, mostly academics | recorded run view / Eclipse | 22% less time, 43% more correct | Medium. Own tool |
| [Arisholm](https://web-backend.simula.no/sites/default/files/publications/Arisholm.2005.2.pdf) | stud, 2 cities | with / without UML | complex task 89% / 46% correct; no time saved | Medium. Students |
| [Scanniello 2018](https://link.springer.com/article/10.1007/s10664-017-9591-4) | 333 observations | with / without UML | close to code helps, far from it hurts | Medium. Abstract only |
| [Codoban 2015](https://www.cs.kent.edu/~jmaletic/cs63902/Papers/codoban15.pdf) | 14 interviews, 217 survey | nothing | 61% need history several times a day | **High** for the need |
| [di Biase 2019](https://arxiv.org/pdf/1805.10978) | 28 mixed | split / mixed change | wrong alarms 1 / 6; defects found the same | Medium |
| [Vibe-GUIDE 2026](https://arxiv.org/pdf/2609.23859) | 16 developers | graph and chat / chat | relations better, code locations worse | Low. Preprint, tiny |
| [Roehm 2012](https://memphis-cs.github.io/comp-7085-8085-2012-fall/papers/Roehm2012ICSE.pdf) | 28 pro | nothing (watched) | nobody used visualization | **High**, but from 2012 |

---

## Table: can Strata answer it?

| Question | Today | What would be needed |
|---|---|---|
| Where is this defined? What does it look like? | **Yes**: click, or hover to peek | – |
| Where is this function called, or this type used? | **Yes**: "called by", "used by" | show the spread on the map too |
| What is this type made of? What can it do? | **Yes**: members and functions, apart | – |
| Which types implement this trait? | **Yes** | – |
| Where is this member used? | **Yes**, line by line with a count | – |
| Who **changes** this member? | **Partly**: all uses in one list | mark reads, changes, creates |
| How is this created? | **Partly**: hidden among the uses | mark the places that build it |
| What happens after this runs? | **Yes**, but everything at once | filter by target: "only what changes X" |
| How do we get here? | **One step only** | the same light-up, going up |
| How does A lead to B? | **No** | path search that shows only those paths |
| What will this change affect? | **Partly**: one function at a time | start from all changed functions, go up |
| What did I change? | **Yes**: glowing lines and a list | the old text next to the new |
| Did I change something by accident? | **Partly** | old text, grouped by function, and removed lines |
| When and why did this change? | **No** | git history of one function, with messages |
| Why was it written this way? | **Partly**: comments and folder / file notes | notes on types and functions; commit messages |
| How do these two similar parts differ? | **No** | two or more functions side by side |
| Where was I just now? | **Partly**: Backspace | forward, marks on visited boxes, a short list |
| Where does this text or error message come from? | **No**: search knows names only | search in the code text |
| Is this dead code? | **Partly**: empty lists, "nothing uses it" | a list of all unused things |
| Is it tested? | **Partly**: T shows tests | "tests that reach this" |
| Which branch ran? What value was it? Why slow? | **No** | needs the running program; use a debugger |

---

## What the evidence says we should do

Ranked by strength of evidence. "Need" = do people have this problem? "Fix" = was a solution shown to work?

**First, keep these.** They match the evidence:

- the panel that fills itself with callers and callees;
- the real code inside the map;
- layout by folder structure;
- arrows only for what is selected;
- peek before jumping, with no delay;
- smooth flights, zero setup, updates on save.

**1. Paths: upstream, A to B, and a filter.** Need: high. Fix: medium (78% against 14%, small test).
- "Show everything that leads here", the mirror of what exists.
- Pick two functions and light only the paths between them.
- Filter downstream by a target: one function, one type, one member.
- Start with this one. It has the best support, and the links are already in Strata.

**2. Several pieces on screen, and an easy way back.** Need: high. Fix: medium, with one test that found no difference.
- Pin a function so it stays while you move on. Two or three is already useful.
- Placed automatically, never by hand.
- A forward key, and a quiet mark on boxes you visited.

**3. Say who changes a member.** Need: medium to high. Fix: not tested on its own.
- Split "used by" into changes, creates, reads. Changes first.
- It also makes number 1 better: "which paths end up changing this?".

**4. Impact of what I just changed.** Need: high. Fix: low, nobody measured it well.
- From all changed functions, show who depends on them.
- Show the old text next to the new, including lines that are gone.
- Uncommitted changes first, as today.

**5. Keep the map still.** Evidence: medium that jumps between columns hurt for the next visit or two; mixed for graphs in general.
- Remember which column each box was in. Leave some free room.
- Re-arrange only when it really no longer fits, or when asked.
- Cheaper to do early, before the map is learned.

**6. Search inside the code, and show the spread.** Evidence: low to medium (two small studies), but cheap.
- Search text, not only names.
- Mark every hit on the map, so you see at once how many and where.

**7. Show the why.** Need: high, the top topic in one survey. Fix: no evidence.
- Allow notes on types and functions, not only folders and files.
- Show the last commit message of a function.

**8. Open in the editor.** Evidence: low, from makers' experience. Very cheap.

## What it says we should not bother with

- **3D, cities, virtual reality.** They win on "which part is big or messy", not on reading code or following calls. And they never became everyday tools in the workplaces studied.
- **Showing all arrows at once.** Arrow graphs break down between 50 and 100 boxes.
- **Edge bundling.** Only useful with hundreds of nodes, makes single paths harder to follow, and barely tested. About 10 folders don't need it.
- **A matrix view.** It wins for big, dense graphs, but loses at following paths, which is what matters here.
- **Fisheye.** Makes aiming and judging position harder.
- **An extra minimap.** People like it, but it can slow them down. Zooming out already does this.
- **A free canvas you arrange yourself.** It eats time.
- **Placing things by similar words.** It confused people.
- **Exact slicing, or ranked lists of suspicious lines.** Hard to build, and people don't work that way.
- **Hand-drawn diagrams.** They go stale. One-sentence notes with a warning when they no longer match are the cheap version.
- **More statistics about the code** (size, complexity, colours for them). They answer a manager's questions, not "how does this work?". This is my reading of the city studies, not a measured result.

## How sure can we be?

- **Fairly sure:** people spend most of their time understanding, go back a lot, and struggle with "what does this affect?".
- **Somewhat sure:** path search, callers always in view, and code side by side help.
- **Not sure:** that a zoomable map is better than a good editor. Nobody has shown it.
- **Cheap way to find out for ourselves:** write down the questions that come up in a normal week, and whether Strata or the editor answered them. One person, but the right person.

## What I could not confirm

- Not opened in full: Ghoniem 2004, Holten 2006, Piorkowski 2016, Scanniello 2018, Nugroho 2009, ReviewVis 2023, Fritz and Murphy 2010, and the two studies on stable graph layouts. They are marked where used.
- Counts in Ko 2007: digits missing in the text I could read.
- Not searched: layout of class diagrams. Whether the order of changes in a review matters: nothing found then, but there are studies. See [13](13_what_people_need.md) and [14](14_changes_learning_ai.md).
- Code Canvas (the Microsoft research prototype) and ExplorViz: their papers did not open, so they are not used here.
