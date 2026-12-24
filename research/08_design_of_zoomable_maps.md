# What makes a zoomable map readable and good-looking

What appears at each distance, how arrows are drawn, where boxes go, and how it looks on a dark background.

**How to read this**
- Looked up on 24 December 2026.
- **Study** = people were tested, and the paper itself was opened. The number of people is given.
- **Abstract** = only the summary could be opened. The numbers inside are missing.
- **Guideline** = a standard or an expert's advice. Not a test.
- **Measured** = worked out here from the colors and code Strata has today.
- **Our reading** = a conclusion drawn here. No study proves it.
- File 02 lists other code maps. File 05 has the studies on reading code. This file doesn't repeat them.
- None of the studies below used source code. They used maps, trees and boxes with arrows. Carrying them over to code is our reading.

## The short version
1. **Move smoothly, but fast.** About half a second was as good as two seconds. A sudden jump was clearly worse.
2. **Don't make people fly back and forth to compare.** Beyond 2 or 3 things to remember, put them side by side. That's the answer for a long path.
3. **Straighten the path.** Few bends and few crossings on the path itself matter more than a tidy map.
4. **One arrow to a whole folder** beats many arrows, and beats bundles.
5. **Layers ("who uses it is above") are not proven better.** One study says worse, one says better. Compact, lined up and with few crossings has the best proof.
6. **Dim, but not too far.** What Strata dims today drops to about 2:1. That is hard to read.
7. **Two Strata colors look the same** with strong red-green color blindness: blue (functions, "uses") and purple (constants).

## 1. What to show at each distance
### What was tested
| Study | People | Compared | Result |
|---|---|---|---|
| Hornbæk, Bederson, Plaisant 2002 [1] | 32 | a map with a small overview, and without | 26 of 32 preferred the overview. On the map with labels at several zoom levels, people were **22% faster without it**. Switching between the two views cost 20% more time |
| same study [1] | 32 | labels at several levels, against one level | The one with several levels: faster, more correct, better liked. The two maps also differed in other ways, so the authors ask for a new test |
| Bederson, Boltman 1998 [2] | 20 | a move of 1 second, against a jump | Fewer mistakes when rebuilding the picture from memory (p=.001). No time lost |
| Shanmugasundaram 2007, following links [3] | 12 | 2 s, 0.5 s, no movement | Mistakes: 10.4%, **9%**, **35.4%**. 0.5 s and 2 s did not differ |
| same work, zooming on subway maps [3] | 16 | slow, medium, fast, no movement | All moving versions were faster than jumping. Speed made no difference. Mistakes: no difference |

In one more test of that work, moving saved time but did not lower the mistakes. So it doesn't help with everything.

The big names of far away must stay useful when you're close. They tell you where you are, and that seems to replace the small overview map. (Our reading.)

### Rules for labels
Map makers worked this out long ago. Been, Daiches and Yap wrote down four rules [4]. They are design rules, not a test:
1. A label never goes away while you zoom in, and never appears while you zoom out.
2. Its place and size change smoothly. No jumps.
3. Labels don't pop in or out while you pan, except at the edge of the screen.
4. What you see depends only on where you are, not on how you got there.

Two notes for Strata:
- **Rule 2 is broken today.** A closed box has its name in the middle. An open one has it at the top left. The name fades out in one place and in at another. Let it slide, or put it at the top left from the start.
- **Rule 4 and "two limits" disagree.** Strata opens a box at one size and closes it at a smaller one, to stop flicker. Keep it, but keep the gap small (18% now).

What Mapbox does [5]: a more important label is placed first, one that would overlap is left out, there are 2 px of free space around each, and a label may try several places before giving up. The default size is 16 px.

**Smooth or in steps?** Both. The **camera** moves smoothly. The **content** changes in steps, with a short fade between them. No study was found that compares a fade with a hard switch. Strata fades in 140 ms. That fits the advice on short feedback [6].

### A plan by distance (our reading)
Map makers have names for ways to simplify [7]: leave out, merge, use one sign for many, shrink to a point, make bigger than it really is.

| Distance | Show | Borrowed from map making |
|---|---|---|
| Whole project | folder names, one sentence each, folder arrows | merge |
| One folder | file names. The folder's name stays | make bigger: names don't shrink with the box |
| One file | types and functions by name, number of members | leave out what's too small, say "+N" |
| One type | members and function headers. Then one thin strip per line | one sign for many |
| Code | text. File and function name stay at the top | — |

- **Text on the map keeps its size on screen** until it's real code. Names between 12 and 22 px. Below about 9 px, don't draw letters, draw a strip. Strata goes down to 5 px for functions and 6.5 px for boxes. (The sizes are opinion. No study was opened that gives a limit for this case.)

## 2. Arrows
### Which direction?
| Study | People | Result |
|---|---|---|
| Holten and others 2011 [8] | 25 | An arrow that gets **thinner** (wide where it starts) was the fastest. **Moving dashes** were the most correct. But all five kinds lay between 1.32 and 1.57 s, and 93 and 97% correct, so the gaps are small |
| Their first study, as told in [8] | not opened | The thinning arrow beat the normal arrowhead, curves that show direction, and colors that show direction. **Adding two signals together did not help more** |

- The arrowheads failed because many pile up at one box. Strata shows few arrows at once, so its arrowheads are fine there. The risk is a function with 20 callers. (Our reading.)
- A cheap step: draw from 3 px down to 1 px, and keep a small head. It works on a picture that stands still. Moving dashes would make the canvas draw all the time.
- A thinning arrow can't also use its thickness for "how many". For folder arrows, keep the thickness and the head.

### Curves and crossings
- One study did two experiments and reports clear differences between straight and curved (Xu and others 2012 [10], abstract). The abstract doesn't say which won, and the paper refused to open.
- Using the bend to show **direction** is a bad idea: it lost in two studies [8].
- Our reading: keep the curves soft. Straight when nothing is in the way.
- 16 people, eye tracking [11]: crossings on the path slowed people down. Crossings at a small angle were worse than those near 90 degrees (p≤.001). With a path of six steps the harm added up. The authors call the study preliminary.
- People look along the **straight line** to the target first. A path that goes away from it is harder to find. Same study, not fully proven.
- So: count the crossings **on the lit path**, not on the whole map.

### Bundles: misleading
15 people followed paths with four ways of saving lines [12]:

| | Time | Correct |
|---|---|---|
| **One line to a whole group** | **9.3 s** | **86%** |
| Lines that merge only when truly connected | 12.8 s | 77% |
| Lines side by side, like a metro map | 13.5 s | not significantly worse than the first |
| Normal bundles | 17.2 s | 77% |

The authors think people lost time working out which line goes where. The first row is what Strata does with folder arrows. **Extend it:** if a function is used by 9 functions in one file, draw one arrow from the file with a "9". Point at it to split it.

### Boxes in boxes
- About 790 people online [13]: drawing groups **on top of** boxes and arrows made following links about 25% less correct. The groups there were colored areas and lines, not neat nested boxes.
- So the frame of a folder should be quiet, and quieter still while a path is lit. (Our reading.)
- No test was found of arrows between boxes at different depths. Good habits: end at the box you can see, stop at its edge, and never cross text. Strata does all three.

### Arrows that leave the screen
| Study | People | Result |
|---|---|---|
| Halo 2003 [9]: rings around far things, against arrows with the distance written on them | 12 | rings 16 to 33% faster |
| Wedge 2008 [14]: thin triangles, against rings | 18, 16 counted | off by 36 px instead of 45 px. No faster. Better in corners |
| Bring & Go 2009 [15]: pulls all neighbours next to you | abstract | clearly faster than panning and zooming |
| Small windows at the edge that show the far end [16] | 12 | 44 to 89% faster than Bring & Go when you must see what's **around** the far end. 15% slower for just counting neighbours |

- Rings and triangles say *where*. In code you want to know *who*. (Our reading.) So put the **name** at the edge, on the line the arrow takes: `Pyramid::update →`. Click it to fly. Point at it to see the code in a small window.
- At most about 6 per side, then "+N". (Opinion.)

## 3. Where boxes go
### Layers against packing: the proof is split
| Study | People | Result |
|---|---|---|
| Pohl and others 2009 [17] | 36 | "Is there a path?" Layers **58%** correct, no direction 93%, right angles 91%. People got stuck where arrows crossed. Not tested: finding who's above, where the authors expect layers to win. The paper doesn't say if the lines had a direction |
| Didimo and others 2014 [18] | 21 | Arrows with a direction, 77 to 122 boxes. Wrong answers: layers **20%**, plain right angles **37%** (p<.001). For paths 25% against 55% |

- Our reading: "up means used by" helps **if** few arrows cross.
- The best proof is for something else. Kieffer and others 2015 [19] let 17 people draw by hand, asked 66 which drawings they liked, and built that. 84 people then used it, against a well-known right-angle layout. Path mistakes fell from **55% to 16%**, time from **29 to 12 s**, on 60 to 120 boxes. What people liked: **compact, lined up on a grid, mirrored, arrows of similar length, few crossings, few bends, loose ends on the outside**.

**For Strata:** don't rebuild the whole map in layers. Keep the columns, which stay put. Use direction only where few things are shown: a path, or one function with its neighbours. Users left, used right. And line up edges: the same gaps and column widths in every folder.

### Keeping the picture in your head
- Studies on graphs that change don't agree. File 05 has them. They could not be opened this time either.
- For code there's better proof (file 05): a file that jumped to another column cost 8.6 s, one that slid down cost 0.9 s.
- So: **the map never rearranges itself to answer a question.** Show the answer beside it.

### A path of 8 to 12 functions, spread over the map
This is the most useful part. Today Strata zooms out until everything on the path fits. Then you only see files. The panel has the steps, but one narrow line each.

**What the studies say**
- Plumlee and Ware 2006 [20], 20 people: comparing by zooming in and out, against windows side by side. Zooming made **many more mistakes**. It was only the faster way for up to 3 or 4 things. Their rule: with more than two or three things to remember, add views, if the other way takes "more than a second or two".
- People keep about **one to three** pictures in their head. A path of 8 doesn't fit.
- A straight path is easier than a bent one (Ware and others 2002 [21], as told in [11] and [19]: straightness helps, and what counts is the arrows that cross **the path itself**, not all crossings).
- Highlighting the right path helps a lot. 32 people [22]: faster with it than without (p<.001), 27 of 32 ranked "no highlight" last. A **wrong** highlight on a path gave no gain.

**The ways to show it**

| Way | Good | Bad | Verdict |
|---|---|---|---|
| Only light it up on the map | shows how spread out it is | too small to read, bent | keep, not enough |
| Fly from step to step | real code, real place | you forget the last one | keep as "next step" |
| **A straight strip beside the map** | order, code, no flying | needs room | **do this** |
| Pull the boxes together, or push others away | all in one place | breaks the picture in your head | no |
| Many small pictures of the map | compares several paths | code can't be read | only to compare paths |

Two research tools for paths use the third way: enRoute [23] and Pathfinder [24] take the path out of the picture, draw it as a straight list, and keep the picture next to it. They were checked with experts looking at their own data, not measured against anything. So the parts have proof. The whole does not.

**The strip, in detail (our reading)**
- One card per step, in a straight line. On each: the file, the function's name, and **the line of code that makes the next call**. A thin arrow goes from that line to the next card.
- 8 to 12 cards, each 3 to 5 lines high. More than 12: fold steps in the same file into one, "3 steps in composer.rs".
- The same number, 1 to 12, on the card and on the map.
- Point at a card: its box lights up on the map, at once. Click: fly there. Arrow keys: next and previous step.
- On the map, only the path gets color. Not every way, unless you ask.

## 4. How it looks
### Contrast on dark
- **Guideline:** text needs 4.5:1. Lines and shapes you need to understand it: 3:1 [25]. Things that can't be used at the moment are free from this.
- The usual formula is too kind to dark colors. A newer one, APCA, gives a score [26]: 90 best for reading, 75 least for blocks of text, 60 for other text, 45 for big text, 30 the least for any text, 15 and below: treat as invisible. It isn't a standard yet.
- Dark text on light reads better than light on dark, and **the smaller the text, the bigger the gap** (several studies, told by [27]). So on a dark map small text must be brighter or bigger.
- Google's advice for dark screens [28]: a dark grey, not black. White text in three strengths: 87%, 60%, 38%. Less strong colors, because strong ones seem to shake.

**Measured on Strata, against its own backgrounds**

| What | Normal contrast | APCA | Good? |
|---|---|---|---|
| code, `#DBDBDB` | 13.6 | 84 | yes |
| blue, green, orange, purple names | 8.6 to 12.1 | 59 to 77 | yes |
| grey notes, `#8A8A8A` to `#9B9B9B` at 11.5 to 12.5 px | 5.5 to 6.8 | 39 to 48 | a bit weak for so small |
| names of functions dimmed to 30% | **1.9 to 2.2** | **10 to 13** | **no, nearly invisible** |
| names of boxes dimmed to 35% | 2.1 to 3.0 | 13 to 21 | no |
| folder arrows at rest, and box borders | 1.9 and 1.3 | — | quiet, on purpose |

### Dim or hide? How strong?
- 8 people, light dots among darker ones on white [29]: a small difference in brightness (10 steps of 100) was **missed 34%** of the time. At 20 steps, 3%. At 30, 2%. A small test, but clear. So what's lit should be **at least 20, better 30, steps brighter** than the rest.
- Strata has room: its text is at 87 and its colors at 71 to 83. Dimmed to 50% on a file, white text is still 4.7:1 and blue 3:1. That's a compromise: enough to find a name, not to read a lot.
- **Rule:** dim names to about 50%, not 30%. Dim fills and borders more, to about 30%. Names keep the picture in your head. Fills don't.
- **Hide** only what's too small, or what you switched off, and say so. Dim everything not involved by the same amount: several greys look like meaning. (Our reading.)

### How many colors
- 38 people [30]: finding a color among others took 0.46 to 0.66 s with **3 or 5** colors, however many things were there. With 7, two colors became slow. With 9, mistakes rose from about 2.5% to 8%.
- Strata has seven: blue, green, purple, yellow-green, orange, yellow, red. Plus those inside the code.
- **Rule:** at most 5 with a meaning at the same time. When a path is lit, turn the "kind" colors down, so only "uses", "used by" and the chosen one stand out.
- About 1 in 12 men see colors differently, mostly red and green [31]. **Measured** with a common simulation of the strongest form (most people have a milder one):
  - blue and purple become the **same color** (difference 2 and 6, about 20 is easy to tell apart). Blue also means "uses". Pink, like `#E08CB8`, is much further from blue (22 and 33), but in one kind it gets close to the green of types (12).
  - members (yellow-green) and "used by" (orange) get close in one kind (12).
- So color is never alone. Strata already has dashed and solid, full dots and rings. Add: uses go right, users come from the left. And `const` written next to the name.

### Time
| What | How long | Why |
|---|---|---|
| something lights up when you point at it | at once, under 100 ms | guideline [32] |
| a preview of code | after 300 to 500 ms of standing still | guideline [32]. Strata: 220 ms |
| the next preview, while one is open | at once | our reading |
| a preview stays after you leave | 500 ms, and you can move into it | guidelines [32][33]. Esc closes it |
| fades and switches | 100 to 200 ms | guideline [6] |
| a short flight, same screen | 200 to 300 ms | guideline [6] |
| a long flight | **400 to 500 ms**, never over 500 | [3] tested 500 ms. At 500 it starts to feel slow [6]. Strata: up to 750 ms |

- **Fly or jump?** Fly. Except when typing through search results: show the result still, and fly only on Enter. (Our reading.)
- **The path of a flight:** out, across, in. 26 people set it to their taste [34]: the curve value was 1.42 on average, and they differed a lot (±0.47). Strata uses 1.3. Fine.
- Any key or wheel stops a flight at once. You must never wait for the map. (Our reading.)
- **Less motion:** the strictest level of the web guideline says motion that isn't needed can be switched off [35]. Strata already jumps if the computer asks for it. A 100 ms fade would be kinder. (Our reading.)
- A zooming talk is not learned better. 1,069 people [36]: a Prezi was *rated* better than slides, but people remembered the same. **Beautiful movement is liked. It doesn't teach by itself.**

**Keyboard.** No study was opened on this. From other tools: keys to see all, see the chosen thing, go one level up, next and previous step. Strata has the first, back and forward. **Missing:** one level up, into the box, to the neighbour.

## 5. What to borrow from well-liked tools
Taken from their own pages. Nobody ran them for this.

| Tool | What it does | What to take |
|---|---|---|
| Figma [37] | `Shift 1` shows all, `Shift 2` shows the chosen thing | the same two keys |
| Heptabase [38] | below 30% zoom only titles, and they grow at 15% and 10% | names grow, relative to the box, as you go away |
| Obsidian Canvas [39] | cards turn into titles, and you choose at what zoom | a setting, if it ever bothers you |
| tldraw [40] | leaves 128 px free around what it shows, or 28% of the width if that's less | more air. Strata leaves 40 px |
| Linear [41] | made the side panel darker than the work area, softened lines, fewer and smaller icons, warmer grey | the panel steps back. Fewer lines, more space |
| VS Code [42] | the first lines of what you're in stay at the top. The path to it is above | the same on the map: `folder › file › type › fn` pinned while the code scrolls |
| Zed [43] | the outline follows the cursor | the panel marks the step you're looking at |
| Sourcegraph [44], GitHub [45] | point: type and text. Click: every use, in a panel | Strata has it. GitHub's extra: buttons for next and previous use |
| Prezi [36] | flies from idea to idea | only for tours |

The pages of Miro and Observable refused to open, so nothing about them is confirmed.

## What Strata should change, in order
1. **The strip for paths** (part 3). Biggest gain.
2. **Dim names to 50% instead of 30%** (part 4). Two numbers.
3. **Purple to pink**, and never blue against purple (part 4).
4. **Flights: 500 ms at most** (part 4). One number.
5. **Names at the edge of the screen** for arrows that leave it (part 2).
6. **One arrow per file with a count**, when many come from the same file (part 2).
7. **The name slides** from the middle to the top, and stays while you're inside (part 1).
8. **Quieter frames and kind colors** while something is lit (parts 2 and 4).
9. **More air**: about 100 px around what you fly to, the same gaps everywhere (part 3).
10. **Arrows that get thinner** (part 2). Try it and look. The gain in the study was small.

**Not worth it:** bundles, layers for the whole map, a small overview map, moving dashes, rearranging the map for a question.

## What could not be confirmed
- **Not opened in full:** Xu 2012, Ware 2002, Bring & Go 2009, the first Holten study, the studies on stable layouts.
- Whether **300 ms** is as good as 500 ms for a flight. The fastest time given in the studies opened was 500 ms.
- Whether a path strip next to a map beats the map alone, or a fade beats a hard switch. No direct test was found.
- The best number of labels per screen. And the colors were only simulated. Someone with color blindness should look.

## Sources
[1] [Hornbæk, Bederson, Plaisant 2002](https://courses.ischool.berkeley.edu/i247/s04/resources/p362-hornbaek.pdf) · [2] [Bederson, Boltman 1998](https://www.cs.umd.edu/projects/hcil/jazz/learn/papers/CS-TR-3964.pdf) · [3] [Shanmugasundaram 2007, thesis](https://mspace.lib.umanitoba.ca/items/5e679804-a2ed-4cd0-8b52-9a3b7df46f77) · [4] [Been, Daiches, Yap 2006](https://cs.nyu.edu/visual/home/pub/infovis06.pdf) · [5] [Mapbox, layers](https://docs.mapbox.com/style-spec/reference/layers) · [6] [Nielsen Norman Group, animation](https://nngroup.com/articles/animation-duration) · [7] [Simplifying maps](https://en.wikipedia.org/wiki/Cartographic_generalization) · [8] [Holten, Isenberg, van Wijk, Fekete 2011](https://petra.isenberg.cc/publications/papers/Holten_2011_AEP.pdf)  
[9] [Baudisch, Rosenholtz 2003, Halo](http://www.patrickbaudisch.com/publications/2003-Baudisch-CHI03-Halo.pdf) · [10] [Xu and others 2012 (abstract)](https://ieeevis.org/year/2012/paper/infovis/user-study-curved-edges-graph-visualization) · [11] [Huang 2008](https://arxiv.org/pdf/0810.4431) · [12] [Bach and others 2017](https://ialab.it.monash.edu/~dwyer/papers/confluentbundling.pdf) · [13] [Jianu and others 2014](https://openaccess.city.ac.uk/id/eprint/15379/1/paper_TVCG2014_groupinfo.pdf) · [14] [Gustafson and others 2008, Wedge (read as lecture slides that quote the results)](https://cs.uwaterloo.ca/~lank/CS889/s20/slides/02.Wedge.pdf) · [15] [Moscovich and others 2009 (abstract)](https://www.microsoft.com/en-us/research/publication/topology-aware-navigation-large-networks/) · [16] [Ghani, Henry Riche, Elmqvist 2011](https://cs.au.dk/~elm/pdf/dyninsets.pdf)  
[17] [Pohl, Schmitt, Diehl 2009](https://www.st.uni-trier.de/diehl/pubs/cae09.pdf) · [18] [Didimo and others 2014 (poster)](https://mozart.diei.unipg.it/gd/gd2014/data/uploads/posters/gd14-poster-1.pdf) · [19] [Kieffer, Dwyer, Marriott, Wybrow 2015](https://ialab.it.monash.edu/~dwyer/papers/hola2015.pdf) · [20] [Plumlee, Ware 2006](https://vislab-ccom.unh.edu/pdfs/PlumleeWareZoom.pdf) · [21] [Ware, Purchase, Colpoys, McGill 2002 (only the record opened)](https://scholars.unh.edu/ccom/977) · [22] [Ephemeral Paths 2011](https://www.cs.ubc.ca/sites/default/files/tr/2011/TR-2011-10_0.pdf) · [23] [enRoute 2013](https://sci.utah.edu/~vdl/papers/2013_bmc_enroute.pdf) · [24] [Pathfinder 2016](https://dash.harvard.edu/handle/1/37373413)  
[25] [W3C, contrast of shapes](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast) · [26] [APCA](https://git.apcacontrast.com/documentation/APCA_in_a_Nutshell.html) · [27] [Nielsen Norman Group, dark mode](https://www.nngroup.com/articles/dark-mode/) · [28] [Google, dark theme](https://codelabs.developers.google.com/codelabs/design-material-darktheme) · [29] [Waldner, Karimov, Gröller 2017](https://www.cg.tuwien.ac.at/research/publications/2017/waldner-2017-vph/waldner-2017-vph-paper.pdf) · [30] [Healey 1996](https://healey.csc.ncsu.edu/publications/15843.pdf) · [31] [National Eye Institute](https://www.nei.nih.gov/learn-about-eye-health/eye-conditions-and-diseases/color-blindness) · [32] [Nielsen Norman Group, hover](https://www.nngroup.com/articles/timing-exposing-content)  
[33] [W3C, hover](https://www.w3.org/WAI/WCAG22/Understanding/content-on-hover-or-focus) · [34] [Van Wijk, Nuij 2003](https://www.win.tue.nl/~vanwijk/zoompan.pdf) · [35] [W3C, motion](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions) · [36] [Moulton, Türkay, Kosslyn 2017](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0178774) · [37] [Figma](https://help.figma.com/hc/en-us/articles/360041065034) · [38] [Heptabase](https://wiki.heptabase.com/newsletters/2024-08-02) · [39] [Obsidian](https://obsidian.md/changelog/2023-02-22-desktop-v1.1/) · [40] [tldraw](https://tldraw.dev/reference/editor/TldrawOptions)  
[41] [Linear](https://linear.app/now/behind-the-latest-design-refresh) · [42] [VS Code](https://code.visualstudio.com/docs/editing/userinterface) · [43] [Zed](https://zed.dev/docs/outline-panel) · [44] [Sourcegraph](https://sourcegraph.com/docs/code-navigation/features) · [45] [GitHub](https://docs.github.com/en/repositories/working-with-files/using-files/navigating-code-on-github)
