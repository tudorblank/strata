# How the mind reads code: eyes, memory, syntax and layout

Notes from studies, collected on 24 December 2026. The question: what do reading and memory studies say about how a zoomable map of code should look?

[File 05](05_what_helps_people_understand_code.md) covers which questions people ask and which tools helped. This file is about eyes and memory. Where both touch a topic, this one only adds what is new.

**How to read this**

- Numbers come from the paper itself. **[abstract]** means I could only read the abstract.
- "Significant" means unlikely to be luck. It does not mean big.
- **Our guess** marks a conclusion I drew. No study tested it.
- Trust. **High**: several studies agree. **Medium**: one decent experiment, or a few small ones. **Low**: tiny, opinions only, or studies that disagree.
- Almost all of this is Java or Python, short pieces of code, and often students. Only one small study here is about Rust.

## The short version

1. **People look at the signature first, then live in the body.** Most reading time goes to calls, conditions and variables.
2. **Tiny code you can almost read is a trap.** People squint instead of opening it, and were slower than with code that is clearly unreadable. Tested once, with 12 students, but it touches the map most directly.
3. **Indentation lets the eye skip.** Big gains with nested `if`s, none in another test. Blank lines group things so strongly that they can mislead.
4. **Whole words as names help.** Colour is far less proven than everybody thinks.
5. **The head holds about 3 to 5 things.** Anything more must stay on screen.
6. **About half of all jumps disappoint**, even for professionals. Better labels before the click are worth more than faster clicking.
7. **People remember places for months**, if things stay put and keep their labels.
8. **After a break, people walk around before they type.** Showing where they were, in order and with the code, helps.

---

## 1. Where the eyes go

**Takeaway.** Nobody reads code like a book. The eye enters at the name and signature, jumps to the lines that do something, and comes back often. How far it jumps depends more on the code than on the person.

| Study | People | Found | Trust |
|---|---|---|---|
| [Busjahn 2015](https://huang.isis.vanderbilt.edu/cs8395-f23/paper/linear-order-eye.pdf) | 14 beginners, 6 professionals | Moves that follow the text order: about 80% for prose, 75% for a beginner's first code, 70% for beginners overall, 60% for professionals | Medium. The two groups mostly read different programs |
| Peachock 2017, repeat in C++ (second-hand, in Peitek 2020) | students (33, says a search listing) | Beginners and others: **no difference** | Failed repeat |
| [Peitek 2020](https://www.se.cs.uni-saarland.de/publications/docs/PSA20.pdf), repeat | 12 beginners, 19 intermediate | **Partly** confirms Busjahn: more experience, more up-and-down jumps. The order of the code itself matters **more** than experience | Medium |
| [Rodeghero 2015](https://web.archive.org/web/2020/https://www3.nd.edu/~cmc/papers/rodeghero_tse15.pdf) | 10 professionals | Signature: 18% of looking time for 12% of the text. Control flow words got **less** than their share | Medium. One short method alone on a screen |
| [Abid 2019](https://arxiv.org/pdf/1903.03358), same task in a real editor | 18 (5 experts, 13 beginners), 63 methods | **Contradicts it**: signatures got 9 to 10% for 10 to 11% of the text. Calls got 44 to 46%. The bigger the method, the more experts go back to the body | Medium, closer to real work |
| [Peterson 2019](https://par.nsf.gov/servlets/purl/10148766), same data as Abid | the same 18 | Time inside a method: calls 40%, `if` 26%, variables 18%, signature 4%. But the signature got a quarter to a third of the **first** looks. Length of a line: no link with time spent on it | Medium |
| [Wallace 2024](https://arxiv.org/pdf/2405.18573) | 10 programmers, 40 methods each | Around a method, people looked most at other methods **of the same class**, then its fields. Callers and callees came **after** that, even though the task needed them. Reading more helped only up to a point | Medium |

**What experts skip.** When one of 5 developers scrolled past the key method, it was on screen and they did not notice it ([Robillard 2004](https://www.st.cs.uni-saarland.de/edu/empirical-se/2006/PDFs/robillard04.pdf)). The authors' idea: you find only what you are looking for. One case, so a hint.

**Beacons** are familiar clues, such as a telling name, that let you recognise code instead of working it out.

- Brain scans, 11 people: recognising takes clearly less effort than working it out. But removing the telling names or the tidy layout made **no measurable difference** ([Siegmund 2017](https://www.se.cs.uni-saarland.de/publications/docs/SPP+17.pdf)). The authors blame their setup: people had just trained on the same snippets.
- Intermediate programmers took 55 seconds with real names and 90 with scrambled ones, and with scrambled names lost their lead over beginners ([Peitek 2020](https://www.se.cs.uni-saarland.de/publications/docs/PSA20.pdf)).
- Code is mostly handled by the brain's problem-solving network, not its language network ([Ivanova 2020](https://www.mit.edu/~hopekean/files/braincode.pdf), 24 and 19 people). Reading code is closer to solving than to reading.

**For the map**

- Signature first, always, at the top. But a signature alone does not explain a function: show **what it calls** too.
- Keep the methods of a type and its fields close together. That neighbourhood gets more looks than the call graph.
- What matters must be marked. Being on screen is not the same as being seen.

---

## 2. Syntax and layout on the page

**Takeaway.** Good names have the best support, then indentation, where there is something to skip. Colour, ligatures and font size have little or none. A [review](https://arxiv.org/pdf/2208.12141) started from thousands of papers, found only 15 usable ones on formatting, and complains about "many null and contradictory results".

| What | Evidence | Verdict |
|---|---|---|
| **Indentation: any or none** | [Morzeck 2023](https://www.scitepress.org/Papers/2023/120875/120875.pdf), 20 people (half professionals): code without it took **179% more time**. [Hanenberg 2024](https://link.springer.com/article/10.1007/s10664-024-10531-y) **[abstract]**, 27 people: 2.13 times as long. The more lines you can skip, the bigger the gain | **Medium** for nested `if`s: both tests are by the same group, on artificial code. Bauer 2019 (next row) also tried **zero** indentation and found no difference. A likely reason (our guess): it helps when there is something to skip |
| **Indentation: 2, 4 or 8** | [Miara 1983](https://www.cs.umd.edu/%7Eben/papers/Miara1983Program.pdf), 86 people: 2 to 4 is best. [Bauer 2019](https://web.archive.org/web/2020/https://www.infosun.fim.uni-passau.de/publications/docs/Bauer19.pdf), 22 people with eye tracking: **no difference between 0, 2, 4 and 8, failed repeat** | Contested. The width is not worth worrying about |
| **Blank lines** | [Hansen 2013](https://arxiv.org/pdf/1304.5257), 162 people: two blank lines inside a Python loop made 59% misread where the loop ends, against 15%. Older studies on readability: no difference | Medium: a gap says "new group", even when that is false |
| **Whole words as names** | [Hofmeister 2017](https://www.se.cs.uni-saarland.de/publications/docs/HoSeHo17.pdf), 72 professionals: 19% faster at finding faults than with letters or abbreviations. [Lawrie 2007](https://www.cs.kent.edu/~jmaletic/cs63902/Papers/Lawrie07.pdf), 128 people: words best, but often no real gap to good abbreviations, and very long names are harder to remember | **High** for words over letters |
| **Syntax colour** | For: [Sarkar 2015](https://advait.org/files/sarkar_2015_syntax_colouring.pdf), 10 people, 8.4 seconds faster (p=.047), less so with experience. Against: [Hannebauer 2018](https://doi.org/10.1007/s10664-017-9579-0), **390 students, no effect** (paper and abstract did not open: the result is second-hand from [this review](https://arxiv.org/pdf/2008.06030), the 390 only from a search listing); [Beelders 2016](https://bop.unibe.ch/JEMR/article/download/2429/3623/8674), no effect, but people liked it | Contested. The biggest test found nothing |
| **One colour for one thing** | [Smith, Cockburn 2001](https://www.st.cs.uni-saarland.de/edu/empirical-se/2006/PDFs/smith01.pdf), 12 people: only signatures were red. People scrolled fast, stopped at red and ignored the rest | Low (a side remark), but useful |
| **Coloured background per block** | [Park 2023](https://icer2023.acm.org/details/icer-2023-papers/32/An-eye-tracking-study-assessing-the-impact-of-background-styling-in-code-editors-on-n) **[abstract]**, beginners: eyes moved differently, understanding stayed the same | Medium: no gain |
| **How many colours** | No study on code. In general: [Haroz, Whitney 2012](https://whitneylab.berkeley.edu/PDFs/Haroz_Whitney_2012_InfoVis.pdf), 5 people per test. More colours made it harder to spot the odd one out and to grasp the whole, unless equal colours sat together. Grouping raised the limit by about 60% | Medium. Tiny, but very controlled |
| **Comments** | [Abdelsalam 2025](https://www.se.cs.uni-saarland.de/publications/docs/APB+25.pdf), 20 students: from 30% worse to 34% better, depending on the code. They took up to 23% of the looks. Most people read the code first. They liked comments more than comments helped them | Medium: it depends |
| **Type annotations** | [Alznauer 2026](https://www.se.cs.uni-saarland.de/publications/docs/APA+26.pdf), 40 people, Python: slightly **slower** with them (67 against 61 seconds), yet nearly everyone felt helped | Medium. Python, so careful with Rust |
| **Line length** | Up to 80 characters is preferred, by opinion only ([review](https://arxiv.org/pdf/2208.12141)) | Low |
| **Order of functions** | [Naim 2024](https://www.se.cs.uni-saarland.de/theses/SamiNaimBA.pdf), student thesis, 12 people: "caller above callee" was liked best, no real gain. Geffen and Maoz 2016 tested it too, but the abstract gives no result | Low |
| **Straight code, without jumping around** | [Alharbi 2024](https://arxiv.org/pdf/2404.02377), 61 Java developers: faster start with straight examples, not more correct | Medium |
| **Font size, ligatures, coding fonts** | **No evidence found.** Only opinions and font makers | None |

**The one about Rust.** 10 students had to find which of ten calls wrongly changed something. Java took 29% longer than Rust on average. The gain was up to 117% when few arguments were `&mut`, and gone when all of them were ([Poos 2025](https://www.scitepress.org/Papers/2025/136475/136475.pdf)). So `&mut` is a real signpost **while it is rare**. Tiny study, one kind of task.

**For the map**

- When code is too small to read, keep its **shape**: indentation, and gaps between blocks.
- A gap between boxes also says "new group". Use gaps on purpose, never by accident.
- Few colours. Equal colours close together. Save the strongest one for what is being asked right now.
- Make `&mut` stand out in signatures. It is the best supported Rust-only idea here.

---

## 3. How much fits in the head, and how people choose where to go

### Memory

- **3 to 5 chunks.** A chunk is one thing you know as a whole. Cowan's [big review](https://memory.psych.missouri.edu/assets/doc/articles/2001/cowan-bbs-2001.pdf) puts the limit there, not at the famous seven. Still debated, but the most used number.
- **About 7 variables with their values**, when remembering is the only job (15 people). When tracing code, over half of the mistakes were **mixing two variables up**, not forgetting. Those who jumped back and forth following the data made more mistakes than those who read straight down. Once the code was split into functions, that difference was gone ([Crichton 2021](https://arxiv.org/pdf/2101.06305)).
- **Many different names cost more than many branches.** Brain scans, 19 people: length and number of different words went along with effort. The usual "complexity" number (counting branches) did not ([Peitek 2021](https://www.se.cs.uni-saarland.de/publications/docs/PAP+21.pdf)).
- **How many things should be lit at once?** Nobody tested this on code. **Our guess** from the above: up to about 5 strong ones, the rest clearly weaker.

### Choosing the next step

"Scent" is what a label promises about the thing behind it ([Lawrance 2013](https://web.engr.oregonstate.edu/~burnett/Reprints/TSE-IFT-2013-asprinted.pdf), 10 professionals: a model that follows the words in names and the links between them predicted moves well. On one of the two bugs, plain word matching was better).

**How often people choose wrong** ([Piorkowski 2016](https://austinhenley.com/pubs/Piorkowski2016FSE_ValueCost.pdf), 10 professionals, 179 jumps; file 05 only had the abstract):

- They expected something useful from 84% of jumps. **51% ended in some disappointment.** Only 5 of the 179 were better than expected.
- When they already expected nothing and jumped anyway, 28 of 29 times there was nothing.

Why it went wrong:

| Problem | What it looks like | What a map could do (our guess) |
|---|---|---|
| False promise | the name says "update", the body only passes it on | show what the body does before the jump |
| Similar words | three things that sound alike | show the file and type next to every name |
| Label answers another question | you need "who changes it?", the name says "what is it" | mark reads and changes on the link |
| The answer is in pieces | you must collect it from five places | show the pieces together |
| Path with no end in sight | people gave up on the **right** path | show how many steps are left |
| No link at all | from the menu text to the code | search inside the text |

More on this:

- 10 students, small program: **88% of searches** led to nothing used later, and 36% of the time went into code that didn't matter. A misleading file name sent half of them to the wrong place ([Ko 2006](https://faculty.washington.edu/ajko/papers/Ko2006SeekRelateCollect.pdf)).
- **The next place is mostly a recent place.** Of seven ways to predict the next jump, "visited recently" was clearly the best, in 3 studies ([Singh 2016](https://austinhenley.com/pubs/Singh2016ICSME_NavModels.pdf), 10 people, and the two it follows).
- Suggestions that use names **and** code links beat names alone ([Piorkowski 2012](https://digitalcommons.memphis.edu/facpubs/3125) **[abstract]**).

### Time

The studies disagree, because they count differently. Ko 2006: 35% of the time on the mechanics of moving. Xia 2018 (file 05): 24%. [Minelli 2015](https://sonar.ch/documents/328164/files/Mine2015b.pdf) (18 developers, 200 hours): only **4%** moving, but 70% understanding and **14% shuffling windows**. Safe to say: understanding is the big part, and arranging things is waste.

---

## 4. Between "only a name" and "all the code"

**Takeaway.** Hiding bodies helps to **find** things. It does not clearly help to **understand** them. Half-readable code is a trap.

| Study | People | Compared | Result | Trust |
|---|---|---|---|---|
| [Smith, Cockburn 2001](https://www.st.cs.uni-saarland.de/edu/empirical-se/2006/PDFs/smith01.pdf) | 12 students | normal code / bodies tiny but just readable / bodies unreadable | Find a signature: 10.7 / 9.3 / **8.2** s. Find a signature, then a call inside: 18.9 / 17.3 / **15.7** s. Find something in a body: 10.5 / 12.3 / 10.0 s, not significant | Medium. Short tasks, no search allowed |
| [Jakobsen 2006](https://www.kasperhornbaek.dk/papers/CHI2006_FisheyeView.pdf) | 16 | normal / extra strip with the **related lines** from the rest of the file | 10% faster overall. Big win for "which things used here are declared in this file" (61 against 92 s). Finding a closing brace got **worse**, because it was hidden | Medium. Own tool |
| [Jakobsen 2012](https://www.kasperhornbaek.dk/papers/InformationVisualizaion2012_TransientPermanentFisheyeViews.pdf) | 14, for 4 to 6 hours | the same, always there / only when called | **Speed gain not repeated.** 12 of 14 still preferred a version with the strip, and "always there" over "on demand" | Medium |
| [Fowkes 2017](https://arxiv.org/pdf/1403.4503) | 6 developers | folding by content / by simple rules | Folding by content was rated more useful. Wanted: comments and headers. Not wanted: getters, housekeeping | Low. Ratings only |
| [Gao 2026](https://arxiv.org/pdf/2504.04553) | 9 experienced, 6 beginners | map with levels and short texts / two usual tools | More time on the map, 75% less reading code. Felt clearer. No proof of better understanding | Low |

**The trap, in detail** (Smith, Cockburn 2001). With "just readable" text, 10 of 12 did not open it. They squinted. In all three search tasks they were slower than with unreadable text, and still **rated the readable one best** in 3 of 4 tasks. So "it looks nice" says nothing here. Both versions beat normal code when looking for a signature.

**No evidence found** for: signatures only against full code for *understanding*; a three-step ladder (name, summary, code); the best zoom size to switch at. File 05 found no test of zoom levels on code either.

**For the map**

- Strata opens a function as soon as its text is about **6 pixels** high (`roomy` in `web/view.js`). Below that you see only a name. So people meet code first in the "just readable" size, the trap.
- Better, by this evidence: below about 9 to 10 pixels don't draw letters. Draw the **shape** of the code as bars, and the signature at a readable size on top. Then switch to real code at once. The pixel number is **our guess**. That "almost readable" loses to "clearly not readable" is measured, once.
- When something is hidden, keep what closes and frames it. Hidden braces cost time.
- "Related lines" should stay visible by themselves, not on a key.

---

## 5. Not getting lost, and coming back

**Takeaway.** Memory for places is strong and long. It needs things that stay put and labels. Getting lost comes from jumps without a visible link.

### Losing the way

- 8 Eclipse developers watched for 2 hours each, 2 more interviewed. Half of those watched lost their way at some point, 8 of 10 had before. Causes: **no visible link between where you were and where you are**, flipping back and forth between two pieces, and side tasks ([de Alwis, Murphy 2006](https://cs.ubc.ca/~murphy/papers/disorientation/disorientation-vlhcc06.pdf)). Their [first report](https://www.cs.ubc.ca/sites/default/files/tr/2005/TR-2005-23_0.pdf) on the same people calls it rare. So: it happens to experts, but not all day.
- 34% of moves between files went back to something just seen, nearly always to compare pieces side by side ([Ko 2006](https://faculty.washington.edu/ajko/papers/Ko2006SeekRelateCollect.pdf)).

### Remembering places

| Study | People | Result | Trust |
|---|---|---|---|
| [Data Mountain 1998](https://courses.ischool.berkeley.edu/i247/s04/resources/p153-robertson.pdf) | 3 groups, 100 web pages | Placing pages by hand beat a bookmark list: faster, fewer mistakes | Medium. Own tool |
| [Czerwinski 1999](https://web.archive.org/web/2020/https://www.microsoft.com/en-us/research/wp-content/uploads/1999/01/interact99.pdf) | 9 of them, 4 to 6 months later | **Not slower after months.** Without the pictures they were soon just as fast, using place and title | Medium. Few people, own layout |
| [Cockburn 2001](https://www.cs.kent.edu/~jmaletic/cs63903/papers/Cockburn01.pdf) | not noted | Flat or 3D: no real difference. More items: slower | Medium |
| [Gutwin 2020](https://graphicsinterface.org/wp-content/uploads/gi2020-22.pdf) | 20 | 700 items on one fixed surface: slower at first, faster on return. Overall equal. 13 of 20 preferred pages | Medium |
| [Mairena 2022](https://graphicsinterface.org/wp-content/uploads/gi2022-25.pdf) | two online tests, about 90 each | Highlighted dots become **landmarks**. On a plain grid, moving or removing them made people lose places. On a picture with more structure, much less | Medium |
| [Hornbæk 2002](https://courses.ischool.berkeley.edu/i247/s04/resources/p362-hornbaek.pdf) | 32, zoomable maps | On the map with good labels at **every** zoom level: 22% faster **without** a minimap, and places were remembered better. On the other map: no gain in time, and memory was better **with** it. 80% wanted the minimap | Medium. Maps, not code |

File 05 has the code versions of this (Code Thumbnails, Thumbview, the word map of code). Code Canvas never published a test with users that I could find.

### Marks and off-screen things

- Marks for places you visited make returning faster, even with many marks. Short lists of recent places cover most returns ([Alexander 2009](https://eprints.lancs.ac.uk/id/eprint/50114/) **[abstract]**, documents, not code).
- Arcs at the edge of the screen that show direction **and** distance of things outside it beat arrows with a number: 16 to 33% faster. Mistakes were about equal in three of four tasks ([Halo 2003](https://www.patrickbaudisch.com/publications/2003-Baudisch-CHI03-Halo.pdf), small map screens).

### Coming back after a break

- 85 programmers, 10,000 sessions ([Parnin, Rugaber 2009](https://sites.cc.gatech.edu/reverse/repository/resumptionstrategies.pdf)): only 10% typed code within a minute. **93% looked at other places before their first edit.** Going straight on in the last method worked well (35% within a minute), but that was possible in only 17% of the sessions. So "take me to the last edit" is not enough.
- [Parnin, DeLine 2010](https://www.microsoft.com/en-us/research/publication/evaluating-cues-for-resuming-interrupted-programming-tasks/) **[abstract]**: 371 programmers asked, then a lab test. Two automatic reminders both **doubled the success** compared with own notes. People strongly preferred the one that shows **pieces of code in the order they were visited**. Number of people in the lab: not confirmed.
- Hiding everything that has nothing to do with the task raised the share of editing, for 16 professionals at their real work ([Mylar 2006](https://www.st.cs.uni-saarland.de/edu/softmine2007/Papers/mylar.pdf), p=.003). Own tool, volunteers, no control group. For 3 of the 16 it got worse.

**For the map**

- Things stay where they are. Strata does this now. Keep it above every other wish.
- Folder and file names must be readable at **every** zoom level. Then a minimap adds little.
- Fixed landmarks (name, place, shape) must not depend on highlights that come and go. Dim the rest, don't remove it.
- A trail: the last 5 to 7 places in order, each with its line of code. Show it when the map opens again.

---

## What does not hold up

- **"Experts read in execution order."** Weak. For the 6 professionals in Busjahn 2015, execution order fitted better than text order. But they had other programs than the beginners, and the repeat found no difference between the groups.
- **"The signature is what people read most."** True for one short method alone. False in a real editor.
- **"Syntax colouring helps understanding."** The biggest test found nothing. People like it, which is a fair reason to keep it.
- **"Seven things fit in the head."** Closer to four, unless it is pure memorising.
- **"Show a miniature of the code."** Not if it is almost readable.
- **People's own ratings.** In five studies here (tiny text, comments, type annotations, minimap, one fixed surface) what people liked and what helped them were different things. So measure, don't ask.

## What I could not confirm

- Second-hand only: Hannebauer 2018, although the case against syntax colour leans on it.
- Not opened in full: Hanenberg 2024, Park 2023, Alexander 2009, Parnin and DeLine 2010, Piorkowski 2012. Peachock 2017 only through Peitek 2020.
- Not found or not readable: Geffen and Maoz 2016 (results), Starke 2009 on skimming, the Code Canvas and code maps papers, Jul and Furnas 1998 on getting lost while zooming.
- Number of people: Beelders 2016 and Data Mountain 1998 (I did not find it in the text I could read).
- Nothing found on: how many boxes to light on a code map, zoom levels for code, ligatures, font size, eye tracking on Rust.

## Sources

Every source is linked where it is used. The ones that carry the most weight:

- Reading order: [Busjahn 2015](https://huang.isis.vanderbilt.edu/cs8395-f23/paper/linear-order-eye.pdf), [Peitek 2020](https://www.se.cs.uni-saarland.de/publications/docs/PSA20.pdf), [Abid 2019](https://arxiv.org/pdf/1903.03358), [Peterson 2019](https://par.nsf.gov/servlets/purl/10148766), [Wallace 2024](https://arxiv.org/pdf/2405.18573)
- Syntax: [Morzeck 2023](https://www.scitepress.org/Papers/2023/120875/120875.pdf), [Hanenberg 2024](https://link.springer.com/article/10.1007/s10664-024-10531-y), [Hofmeister 2017](https://www.se.cs.uni-saarland.de/publications/docs/HoSeHo17.pdf), [Hannebauer 2018](https://doi.org/10.1007/s10664-017-9579-0), [review of formatting 2023](https://arxiv.org/pdf/2208.12141), [Poos 2025, Rust](https://www.scitepress.org/Papers/2025/136475/136475.pdf)
- Memory and choosing: [Cowan 2001](https://memory.psych.missouri.edu/assets/doc/articles/2001/cowan-bbs-2001.pdf), [Crichton 2021](https://arxiv.org/pdf/2101.06305), [Piorkowski 2016](https://austinhenley.com/pubs/Piorkowski2016FSE_ValueCost.pdf), [Singh 2016](https://austinhenley.com/pubs/Singh2016ICSME_NavModels.pdf)
- Hiding code: [Smith, Cockburn 2001](https://www.st.cs.uni-saarland.de/edu/empirical-se/2006/PDFs/smith01.pdf), [Jakobsen 2006](https://www.kasperhornbaek.dk/papers/CHI2006_FisheyeView.pdf), [Jakobsen 2012](https://www.kasperhornbaek.dk/papers/InformationVisualizaion2012_TransientPermanentFisheyeViews.pdf)
- Places and coming back: [Czerwinski 1999](https://web.archive.org/web/2020/https://www.microsoft.com/en-us/research/wp-content/uploads/1999/01/interact99.pdf), [Hornbæk 2002](https://courses.ischool.berkeley.edu/i247/s04/resources/p362-hornbaek.pdf), [Mairena 2022](https://graphicsinterface.org/wp-content/uploads/gi2022-25.pdf), [Parnin, Rugaber 2009](https://sites.cc.gatech.edu/reverse/repository/resumptionstrategies.pdf), [Parnin, DeLine 2010](https://www.microsoft.com/en-us/research/publication/evaluating-cues-for-resuming-interrupted-programming-tasks/)
