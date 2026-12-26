# Seeing the borrow checker

Can Strata show how a borrow lives next to other borrows, in a way that is true and helps?

Written on 2026-12-26. Local tests used the installed rustc 1.100.1 (stable, 2026-11-25), on Linux.

- **checked** = I ran it here, on small files of my own, on a copy of `borrow_check.rs`, or on Strata's own code.
- **claimed** = a page or paper says it. I did not test it.
- **loan** = one act of borrowing (`&x`, `&mut x`) and the stretch of code where the compiler protects `x` because of it.
- **reborrow** = a borrow made through another reference (`&mut *first`).

## The short answer

1. The scope idea is right about nesting and wrong about where a borrow ends. It ends at the **last use**, not at a `}` and not at the next borrow. It can also skip lines.
2. The true ranges can be had from the normal stable compiler, with one special flag, even when the code has a borrow error. Checked. The format of that output is not stable.
3. For errors, the plain `cargo check` JSON already holds the two to four places that matter. That is the cheapest true picture.
4. rust-analyzer can't help: it removed its own borrow checker in August 2026.
5. Drawing this correctly is hard. RustViz, a university project, has 194 open issues marked as bugs. Showing nothing is better than showing something false.

## 1. Is a borrow a scope? A check of `borrow_check.rs`

The file compiles and runs, so every "ALLOWED" in it is true. These are the real ranges, read from the compiler's own dump (checked):

| Borrow | What it borrows | Real lines | What the comment says |
|---|---|---|---|
| `first` | `name`, mutable | 6 to 32 | "ends HERE" on 36 |
| `second` | through `first`, shared | 9 to 15 | "end HERE" on 19 |
| `third` | through `first`, shared | 12 to 13 | "end HERE" on 19 |
| `fourth` | `first` itself, mutable | 19 to 21 | "ends HERE" on 24 |
| (no name) | `*first`, mutable, for `push_str` | 24 | not mentioned |
| `fifth` | `*first`, mutable | 28 to 29 | "ends HERE" on 32 |
| `sixth` | `name`, shared | 36 to 37 | |

So the comments mark the line that **needs the old borrow gone**. The borrow was already over by then. That is the one correction to make, and it matters: "`second` ends at 19" suggests that making `fourth` ends `second`. It does not. If `second` is used once more after line 19, nothing ends early. The compiler refuses the program with E0502 (checked: I added `println!("{}", second);` after line 21).

A second, smaller point: `second: &String = &first` is not a `& &mut`. The written type makes the compiler look through `first`, so `second` points at the text itself. `first` is still locked against writing while `second` lives.

### Where the `{}` picture fits

- **Nesting.** A reborrow must fit inside the borrow it came from. `fifth` (28 to 29) sits inside `first` (6 to 32). While the inner one lives, the outer one sleeps, and then it wakes up. This is the best part of the idea.
- **Straight code.** With no branches and no loops, a borrow is one unbroken range of lines.
- **Values with a `Drop`.** A lock guard does last until its `}`, because its drop counts as a last use. Checked with `m.lock().unwrap()`: the loan runs to the closing bracket.

### Where it misleads

All checked here.

| Case | What really happens |
|---|---|
| Last use | The borrow ends mid-block, with no bracket there. This is called non-lexical lifetimes ([RFC 2094](https://rust-lang.github.io/rfcs/2094-nll.html)). |
| Two shared borrows | They may cross: one ran over lines 3 to 5, the other over 4 to 6. Brackets can't cross. |
| `if/else` | A reference read only in the `if` arm leaves the `else` arm free. There, `s.push('x')` is allowed. One bar over both arms would be false. |
| Loops | With `r = &a` at the end of the body and `r` read at the top, the loan covers lines 8, 5 and 6, with a hole at line 7. It goes around, not down. |
| Reassigning | `r = &b` frees `a`. One variable, two loans. |
| Two-phase borrows | `v.push(v.len())` compiles, although the `&mut v` is written first. It is only reserved until the call starts. |
| Holders | `let p = make(&s)`: `p` is not a reference, but it keeps `s` borrowed. |
| Conditional returns | `match map.get_mut(&1) { Some(v) => v, None => { map.insert(..) .. } }` gives two errors on stable, though nothing is wrong. The next checker accepts it. |

**Verdict:** keep the word "scope", but say "a borrow is a scope that ends at the last use, and may have holes". Draw bars beside the lines. Don't draw boxes around blocks: a box promises a `}`.

### The rules are about to change

The new checker ("Polonius Alpha") has been on by default on nightly [since August 2026](https://blog.rust-lang.org/2026/08/04/enabling-polonius-alpha-on-nightly). A [pull request to put it in stable](https://github.com/rust-lang/rust/pull/167995) was opened on 2026-12-21 and was still open when I looked. It accepts the conditional return above. The blog says it does equal or more work than today's checker, with 2 to 3 times slower as the worst case seen.

Checked here: `-Zpolonius=next` on 1.100.1 accepts both of my conditional-return tests.

## 2. The tools

Stars, dates and compiler pins come from the GitHub API on 2026-12-26. I did not run any of these tools: the last two columns are claimed.

| Tool | Licence | Last release | Compiler it needs | Broken code? | Whole projects? |
|---|---|---|---|---|---|
| [RustOwl](https://github.com/cordx56/rustowl) (5291 stars) | MPL-2.0 | 0.4.0, 2026-05-28; commits this week | its own, nightly-2026-10-03 | yes, for borrow errors | yes |
| [Aquascope](https://github.com/cognitive-engineering-lab/aquascope) (3237) | MIT | 0.4.0, 2026-05-04 | nightly-2026-05-01 | yes, shows the missing right | snippets in books |
| [RustViz](https://github.com/rustviz/rustviz) (2866) | MIT | 2.1.1, 2026-11-26 | nightly-2026-05-01 | **no** | one file at a time |
| [Flowistry](https://github.com/willcrichton/flowistry) (3081) | MIT | 0.5.44, 2025-09-22; commits May 2026 | nightly-2026-05-01 | no, it must type-check | yes |
| [BORIS](https://github.com/ChristianSchott/boris) (66) | none stated | none; last change 2024-12-13 | none | very limited | unknown |
| [Ownsight](https://docs.rs/ownsight-cli) (0) | MIT or Apache-2.0 | 0.1.2, 2026-03-26 | none in its simple mode | guesses | no |
| [REVIS](https://arxiv.org/abs/2309.06640) | not found | 2023 paper | none | **yes, that is its point** | yes |
| [RustRover](https://jetbrains.com/help/rust/variable-lifetime-visualization.html) | closed | help for 2026.3 | the user's own | only then | yes |

### RustOwl
- **Picture:** coloured underlines in the code, for the variable under the cursor. Green: the variable is alive (wavy: alive on some paths). Blue: borrowed shared. Purple: borrowed mutably. Orange: moved, or a call. Red: a lifetime error.
- **Data:** the compiler's own facts, run through the old, exact Polonius solver (seen in its source). So it is close to the truth, but it may differ from what today's stable checker decides.
- **Runs:** after each save. In Neovim and Emacs you rest the cursor for two seconds. I found no speed numbers.
- **Users:** [222 points on Hacker News](https://news.ycombinator.com/item?id=43052635) in February 2025. One comment: simple cases don't need it, complex ones would. The most discussed issues are mostly about setup: installing failed, a missing `libLLVM.so`, a crash with another Rust version. I found no measured benefit.
- **Weak spot (my view):** you have to know five colours, and an underline can't show which borrow sits inside which.

### Aquascope
- **Picture 1, rights:** next to each line, a small table of which rights a path gains or loses: **R** read, **W** write, **O** own. In the code, a filled letter means the right is there. A hollow one means it is missing, which is the error.
- **Picture 2, running:** the stack and heap at chosen moments, with arrows. The snippet is really run, in Miri.
- **Correctness:** the paper argues that its rights model follows from the compiler's rules. It says openly that it does not fully cover errors about lifetime parameters.
- This is the only picture with a measured result behind it (section 4).

### RustViz
- **Picture:** one vertical line per variable beside the code, with dots for moves and borrows and arrows between the lines. Hover for a sentence.
- **Data:** the first version was annotated by hand. Version 2 reads the compiler's data. Version 3, based more fully on borrow-check facts, is being built.
- **Correctness:** its own page says some drawings are known to be wrong. On 2026-12-26 it had 194 open issues marked `bug`, and 45 marked as needing better compiler data.
- **Worth copying:** its self-test. After each statement it adds `let _ = &mut x;` or `let _ = &x;`, compiles, and compares the answer with the drawing.
- **Users:** students asked for a key, because they could not tell what single and double lines meant ([2022 paper](https://web.eecs.umich.edu/~comar/rustviz-vlhcc22.pdf)).

### Flowistry
- **Picture:** click a value, and all code that can't affect it, or be affected by it, fades out. No new marks at all.
- **Limits it states:** `Arc<Mutex<T>>` and similar can hide relevant code. A large function can take up to 15 seconds.
- Not about borrows, but fading is a good way to draw less.

### REVIS
- **Picture:** beside the code, only on an error: a vertical bar for how long something lives, arrows for the events, one line of advice.
- **Data:** it reads the wording of the compiler's error message, code by code, for eight errors. So it needs no special compiler, but it depends on that wording.
- **Users:** too few to measure anything. Six students gave data. Two of the three with the tool said it was useful.

### RustRover
- **Picture:** a vertical blue line on the left for the variable's life, and a pair of comments on the right. Only when the borrow checker reports an error, and only with the on-the-fly linter on. Added in [2024.3](https://www.jetbrains.com/rust/whatsnew/2024-3/).
- I could not find which error codes it covers.

### Smaller and older ones
- **BORIS:** a master's thesis. Hand-written analysis on top of rust-analyzer, without the compiler's answer. Its author [warned](https://users.rust-lang.org/t/boris-an-ownership-and-borrowing-visualizer/105877) of bugs and very limited error pictures. One reader said that loops needed more work and that compiler messages were enough for them.
- **Ownsight:** its simple mode only reads the text. Last-use endings are on its list of things not done, so it can't get this file right.
- **"Graphical depiction of ownership and borrowing"** ([2017, CC BY 4.0](https://rufflewind.com/2017-02-15/rust-move-copy-borrow)): a drawn poster, not a tool. A lock for `&mut`, a snowflake for `&`: the owner is locked, or frozen. Two good words.
- **RustLIVE:** a VS Code extension from a dissertation. The document would not load for me, so I can't judge it.
- **Miri:** runs the program and watches its pointers. It finds broken `unsafe` code, only on the paths that run. It is not a picture and not about compile errors. Tree Borrows is still an [optional, experimental flag](https://github.com/rust-lang/miri).
- **rustc's own drawing:** `--error-format=human-unicode` prints the error with nicer lines. It still needs an unstable flag on 1.100.1 (checked).

### rust-analyzer
- It had its own borrow check. It was [removed on 2026-08-05](https://github.com/rust-lang/rust-analyzer/pull/23043) with the words "Our borrowck is both hopeless and not important". Older pages on the web still describe it.
- It still offers small in-line hints, all off by default ([settings](https://rust-analyzer.github.io/book/configuration.html)): left-out lifetimes in signatures, implicit drops, hidden reborrows. `implicitDrops` is useful here, because a drop can be the last use.

## 3. Where the data can come from

| Source | Truth | On broken code | Trouble |
|---|---|---|---|
| **A. `cargo check` JSON** | exact, but only the 2 to 4 places of an error | yes, that is when it speaks | labels are plain words and can change; silent on correct code |
| **B. The compiler's dump** (`-Zdump-mir=nll`) | exact for today's stable checker | yes, see below | text made for compiler developers; any new Rust version can change it |
| **C. The compiler as a library** (`get_bodies_with_borrowck_facts`) | exact, and structured | probably the same as B, not tested | tied to one exact compiler version; needs the `rustc-dev` part |
| **D. `rustc_public`** (was "stable MIR") | meant to become the steady way | - | a search of its repository for "borrowck" found nothing |
| **E. rust-analyzer** | none any more | - | removed |
| **F. Only reading the text** | guesses | yes | can't see types, so it can't see a `Copy`, a holder or a drop |

### B in detail (all checked)

`RUSTC_BOOTSTRAP=1 rustc -Zdump-mir=nll -Zdump-mir-dir=DIR` on the ordinary stable compiler writes one file per function: every loan, where it is made, which points its region covers, and line and column for each step.

A throwaway script of 50 lines turned that into the table in section 1. The steps:
1. Read the loans and their regions.
2. Start where the loan is made and walk forward along the control flow, while still inside the region. **The region alone is too big:** when a variable is reassigned, it can hold lines from before the borrow.
3. Keep only steps in the user's own file, not inside macros such as `println!`.

**When does it still answer?**

| State of the code | Dump written? |
|---|---|
| Borrow error in this function | yes |
| Type error in another function | yes |
| Unknown name in another function | yes |
| Missing expression in another function (`{ 1 + }`) | yes |
| Type error in this same function | **no** |
| A missing `}` anywhere in the file | **no** |

**Time**, on Strata's own 14 251 lines, with packages already built and incremental building off. The machine was busy with other work, so take these as rough:

| Run | Seconds |
|---|---|
| Plain check | 3.4 to 5.1 |
| Dump of one function name (65 bodies matched) | 2.8 to 3.6, and twice about 7 |
| Dump of everything (3132 bodies) | 4.6 to 7.5, 158 MB on disk |

So: ask for one function, not for all. The cost is mostly the check itself, not the dump. The first run also builds every package (about 32 s here).

**Things that go wrong:**
- **Incremental building** writes only the functions that changed. If nothing changed, there are no files and no error. This can be a gain (keep the old answers, read only the new ones) or a nasty surprise.
- `RUSTC_BOOTSTRAP=1` in the environment made cargo build every package again. It needs its own target folder, or it will fight the user's builds.
- **The new checker breaks this route.** With `-Zpolonius=next`, the compiler accepted the conditional return, but the `nll` file still showed the old, longer loan. The picture would show a conflict that isn't there. A separate dump (`-Zdump-mir=polonius`) lists the real reach of each loan, as an HTML file.

### C in detail

RustOwl reads the compiler's facts this way (seen in its source). Aquascope, RustViz and Flowistry also link against the compiler. The function's [own comment](https://github.com/rust-lang/rust/blob/main/compiler/rustc_borrowck/src/consumers.rs) says to expect regular changes. The framework three of them share says pinning to one nightly is ["the only sensible way"](https://github.com/cognitive-engineering-lab/rustc_plugin).

For Strata that means shipping or downloading a second compiler, and checking the user's project with a compiler they don't use. On this machine it isn't possible at all: the packaged rustc has no `rustc-dev` part (checked, "can't find crate").

### Licences

rustc is MIT or Apache-2.0, and running it as a separate program puts no terms on Strata. MIT code can be reused with its notice. RustOwl is MPL-2.0: files taken from it stay under that licence. BORIS states none, so don't copy it.

## 4. What people get wrong, and what was measured

### The main study
[Crichton, Gray and Krishnamurthi, 2023](https://arxiv.org/abs/2309.04134). 36 learners first, then readers of a changed Rust Book. I read the paper's results.

| The 36 learners, before | Correct |
|---|---|
| Say why the compiler rejects a program | 64% (78% without the lifetime-parameter tasks) |
| Fix it | 46% |
| Show what would go wrong if it were allowed | 31% |

**People can read the rule. They don't see the harm, and they often can't fix it.** Typical wrong fixes: a `.clone()` that quietly breaks the program (one "fixed" version reverses only half the list), or `'static` because the error message suggests it (12 of 16 people).

After the new chapter with the rights and stack pictures:
- Test score from **48% to 57%** (N = 342, d = 0.56).
- 81% read the rights picture correctly. 93% read the arrows in the stack picture correctly.
- Fixing one overlapping-borrows task rose from 35% to 52%.
- The gain was mostly in fixing and in seeing the harm, less in spotting the error.

Limits: the chapter's text changed together with the pictures, so nobody knows how much the pictures did alone. And 57% is still not much.

### Others
- [Zhu and others, 2022](https://par.nsf.gov/servlets/purl/10321050), 101 Rust programmers: 85.1% were at least sometimes confused by lifetime rules, against 52.4% for ownership rules. Only 10.0% always understood lifetime errors, against 39.6% for ownership errors.
- RustViz in class, 2022: 47% found the pictures very helpful, 46% helpful. No comparison group. The question most often failed (about 30% wrong) needed non-lexical lifetimes: borrows that end before the `}`. **That is exactly what the `{}` picture hides.**
- REVIS, 2023, six students: borrow and ownership errors took only about 3% of error-fixing time. Small, and one course, but it says: don't build the whole IDE around this.
- [Rust blog, March 2026](https://blog.rust-lang.org/2026/03/20/rust-challenges): basically every beginner struggles with it, experts mostly stop complaining.

I found no study that compares these pictures with each other, and none that measures such pictures inside an editor over time.

**What this means (my reading):** a picture that only repeats "these two overlap" helps with the part people already get. A useful one also answers **"who still needs the old borrow, and where?"**, because that place is where the fix often is.

## 5. Drawing the errors from `cargo check` alone

All codes below were produced here with small files, and the places come from the JSON. **Bold** is the place marked primary. The others carry a label.

| Error | Places in the JSON | Drawing |
|---|---|---|
| **E0382** used after move | declared, moved here, **used here** | a "moved" mark, then a hollow mark at the use |
| **E0382** in a loop | the loop, **moved here, in previous iteration**, declared | one mark and an arrow going back up to the loop's head |
| **E0499** two `&mut` | first borrow, **second borrow**, first used later | a line from the first borrow to its later use, cut by the second |
| **E0499** in a loop | **borrowed in the previous iteration**, first borrow used here | the arrow back up again |
| **E0502** shared and `&mut` | borrow, **conflict**, used later | the same as E0499, thin line for shared |
| **E0502** with a drop | borrow, **conflict**, and the `}` where it is dropped | end mark on the `}` with the words "dropped here" |
| **E0505** moved while borrowed | declared, borrow, **move**, used later | the same, the cut is a move |
| **E0506** assigned while borrowed | borrow, **assignment**, used later | the same, the cut is a write |
| **E0597** doesn't live long enough | declared, **borrow**, dropped here, used later | the owner's bar stops, the borrow's line runs on past it |
| **E0716** temporary dropped | **temporary made**, freed at the `;`, used later | the same shape; the fix (a `let`) is in the JSON |

Six of the seven codes have one shape: **start, trouble, still needed here**. One drawing serves them all. E0382 is the other shape.

Limits:
- The JSON does not name the roles. "Later used" is only in the label's English words. If a label is unknown, show the plain label at its place and draw no line.
- It gives points, not ranges. Between two points there may be a branch or a loop. Use a thin line meaning "needed again at", not a solid bar meaning "borrowed on all these lines".
- Some errors have no later use. In the conditional return, the label says "returning this value requires that `*map` is borrowed". The line then leads to the function's edge.

## 6. Three drawings for `borrow_check.rs`

### Drawing A: bars beside the code (correct code, on request)

Click `name`. Its borrows appear in the margin, each reborrow one step to the right of its parent. `┃` is mutable, `│` is shared, `·` means the outer one is asleep.

```
                                            first  through first
 3  let mut name = String::from("Orange");
 6  let mut first = &mut name;               ┏
 9  let second = &first;                     ·  ┌ second
10  println!("{}", second);                  ·  │
12  let third = &first;                      ·  │  ┌ third
13  println!("{}", third);                   ·  │  └
15  println!("{}", second);                  ·  └
19  let fourth = &mut first;                 ·  ┏ fourth
20  **fourth = String::from("Apple");        ·  ┃
21  println!("{}", fourth);                  ·  ┗
24  first.push_str(" Juice");                ┃
25  println!("{}", first);                   ┃
28  let fifth = &mut *first;                 ·  ┏ fifth
29  println!("{}", fifth);                   ·  ┗
32  println!("{}", first);                   ┗
36  let sixth = &name;                       ┌ sixth
37  println!("{}", sixth);                   └
```

What it teaches at a glance: `second` ends on 15, four lines before `fourth` needs it gone. `first` never dies in the middle, it sleeps. In other code, a hole or a branch is a gap in the bar.

(`third` stands further right only because `second` is still there. It is a neighbour of `second`, not its child.)

Needs route B. The nesting comes from which reference a loan was made through, and that is in the dump.

### Drawing B: start, trouble, still needed (only on an error)

The same file with `println!("{}", second);` added after line 21. The compiler reports E0502 with these three places (checked):

```
 9  let second = &first;            ○ borrowed here, shared
                                    ╎
19  let fourth = &mut first;        ✕ needs it alone
                                    ╎
22  println!("{}", second);         ● still needed here

    Without line 22, second would end at line 15.
```

The last sentence is the useful part: it points at the line to move or remove. The three places need only route A. "Would end at line 15" needs route B, so leave it out until B exists. The other lines fade.

In the zoomed-out map, the function's box could carry the same three marks, joined by the thin line.

### Drawing C: what may I do here? (the line under the cursor)

With the cursor on line 12:

```
name     locked   by first, until line 32
first    frozen   by second (until line 15) and third (until line 13)
second   can read
```

"Locked" = can't be touched directly. "Frozen" = can be read, not changed. It is the rights table from the study, in words, for one line only. Same data as A, turned sideways. No colours to learn.

### Which one first

**B first.** It appears at the moment help is needed, uses output that an IDE must read anyway, needs no special compiler and costs no extra run. It also aims at what people fail at: finding the place that keeps the borrow alive.

**Then A**, for the variable you click, as the on/off helper that was asked for. It is the one that teaches, and the data for it is proven to exist. **C last**, as a few words in the side panel, once A's data is there.

## What Strata should take from this

**Must have**
1. **Drawing B for the six "start, trouble, still needed" errors, plus the moved one.** Reason: true, cheap, at the right moment. Easy to medium: read the JSON, sort places by label, fall back to plain labels. Strata does not run `cargo check` today, so that part must exist first.
2. **Say "ends at the last use" everywhere.** Never draw a borrow as a block. Reason: it is the question students failed most. Costs nothing.
3. **Show nothing when unsure.** If the dump can't be read, or the function has a type error, say "can't tell while this function has a type error". Reason: a wrong picture teaches a wrong rule. Easy, but needs discipline.

**Great**
4. **Drawing A for one clicked variable.** Reason: this is the wish itself, and the ranges are the compiler's own. Medium: a reader for the dump, the forward walk, a separate target folder, and a new reader when the new checker reaches stable.
5. **A self-test like RustViz's.** Insert a use, compile, compare with the drawing. Reason: without it nobody knows whether the bars are right. Medium.
6. **Drawing C in the panel.** Reason: closest to the picture that was measured to help. Easy after 4.
7. **"Dropped here" at a `}`** when a drop is what keeps a borrow alive (lock guards). Reason: it can't be seen in the text at all. Easy after 1 for errors, after 4 for the rest.

**Skip**
8. **Linking against the compiler.** Reason: it ties Strata to one nightly and can't be built with this machine's normal Rust package. Hard, and the work never ends.
9. **Our own borrow checker, or guessing from the text.** Reason: rust-analyzer gave up on it, and text alone can't see types or drops. Very hard.
10. **Colouring all borrows in a file at once.** Reason: that is the visual slop the owner ruled out. One variable at a time.
11. **Stack and heap pictures, Miri.** Reason: good in a book, but it must run the program and needs nightly. Hard. Maybe later for `unsafe`.
12. **Animation of a borrow "moving".** Reason: I found no evidence that it helps.

## Traps

- **The dump's format is not a promise.** Remember the compiler version with each reading, test on every new Rust release, and turn drawing A off for versions that were not tested.
- **The new checker may reach stable soon.** From then on the `nll` file can show loans that are too long. Watch pull request 167995.
- **Missing files, no error**, when an incremental build has nothing to do.
- **Never share the user's target folder** for the special run. Packages would be rebuilt again and again.
- **`cargo check` runs the project's build scripts and macros.** That is running someone's code. The existing "careful" setting must cover this too.
- **Label wording can change** between compiler versions. Match loosely and fall back to the label itself.
- **Line numbers go stale** as soon as someone types. Fade the drawing at once, and redraw after the next check.
- **Macros and hidden borrows.** `println!` alone makes several loans. Showing them all buries the real one. `borrow_check.rs` has 26 loans in the dump and 6 with a name.
- **Lifetime parameters are a different problem.** `'a` in a signature is a promise between functions, not a range of lines. The study's authors could not fully fit it into their picture. Don't pretend the bars explain it.
- **Interior mutability.** "Frozen" is not true for what is inside a `Cell` or a `Mutex`. Say "can't be changed through this name".

## What I could not verify

- Which error codes RustRover draws. No list found.
- RustOwl, Aquascope, RustViz, Flowistry, BORIS and Ownsight were not run. What is said about them comes from their pages, source, issues and papers.
- RustLIVE: the dissertation refused to load. REVIS: I found no source repository, so its licence and state are unknown.
- How the dump behaves on a very large project or one with many crates. Strata's own code was the largest test.
- Whether the new checker will reach stable, and in which version. The team aimed for the end of 2026.
