# Strata as a Rust IDE

An idea to debate. Nothing of this is built, and nothing is decided.

- **Part 1** is the idea, as it was proposed.
- **Part 2** is an honest answer to it, after the research in `research/`.

# Part 1: the idea

**A full Rust IDE that is spatial.** You add a file, and it becomes a box of its own, divided into what's in it, with clear lines
to what it depends on. Everything you'd get from a fully set up VS Code or from RustRover is there too.

## 1. One file, from text to map

- **Zoomed in all the way:** you see the whole file and read it like any text file.
- **Zoom out:** the file slowly divides into its types and functions, the way Strata shows it now.
- **Zoom out more:** more files, folders, dependencies, everything.
- **Double click any `.rs` file:** back to the plain text. From there you can always zoom out again.

## 2. Edit anywhere

You can edit the code in *any* view. Not only in the plain text, but also in the divided one, right inside the box of a function.

## 3. A side bar with more tabs

- What's there now becomes one kind of side bar: **Overview**. It tells as much readable information about your project as possible.
- **Folders:** your folder structure.
- And more, when it's useful.

## 4. It keeps up by itself

No more "the project changed, click to resync". Strata notices and updates itself, probably with a cache, so it stays fast.

## 5. A `.strata` file in the project

- What Strata knows about a project (notes, boxes you moved) lives in a file inside the Rust project.
- What's a "Strata project" now becomes a **workspace**: it reads the `.strata` file and builds the same setup again.

## 6. One history

Ctrl Z undoes the last thing you did, whatever it was: a deleted line, a note, a box you moved.

## 7. Refactoring that you never think about again

- **Rename a function** where it's written, and every use changes with it. No searching, no "replace all".
- **Change the folder structure** without hassle: `mod.rs`, `mod` lines, `use` paths and everything else follow.
- **Smart use of crates** that changes the code along with it.
- The computer does this with what it *knows* about the code. Not an AI.

## 8. See the borrow checker

- A helper you turn on and off, that lets you *see* how a borrow works together with other references, shared or mutable.
- The thought behind it: borrowing has **scopes**, a bit like `{}`. `borrow_check.rs`, next to this file, shows that step by step.
- It should help people understand it, instead of fighting a compiler that's trying to help them. rust-analyzer or cargo may help here.

## The hard rule

**No visual slop and no bloat.** Everything has to mean something and do something for you. Otherwise people get tired of it, and a
program that makes writing Rust a breeze turns into one that makes you despise it.

Rust is thought out beautifully. This should be a new and beautiful way to discover it, for anyone.

# Part 2: an honest answer

**Yes, but not as "a full IDE that replaces RustRover".** Rather: **a map you can write in**, that takes over one job after the other.

- **For it:** no living tool was found that goes from the whole project down to the text *and* lets you type there. And the refactoring you
  want is what Rust people have asked for since 2019 and still don't have outside RustRover.
- **Against it:** no proof was found that an editor on a map beats tabs. Most who tried stopped. Zed, with very experienced people, took
  five years to its 1.0. Most of an IDE is boring work that nobody praises, but everybody misses.

So every step below has to be useful by itself. If we stop after any of them, Strata is still better than before.

## Your ideas, one by one

### 1. One file, from text to map: **the strongest part**

Code Bubbles, Light Table, Debugger Canvas and Haystack all heard the same wish: give me the whole file back. You have it built in.

One thing has to be decided: you want the second click to *go to* a box, and a double click on a file to show the *plain text*. Those are
the same two clicks. **Proposal:** the second click on a file always opens its plain text, slow or fast. Folders and functions work as they do now. Zoom
out of the text, and it divides.

### 2. Edit anywhere: **yes, but not first**

It works if the file stays the truth and every box is only a window onto a piece of it. Two things come before it:

- **Boxes that survive half-finished code.** Strata's reader gives up on the whole file when one bracket is missing, and while you type
  one nearly always is. rust-analyzer's parser copes with that.
- **Everything has a place.** `use` lines and comments between functions need a box too, or they become invisible. That happened to Haystack.

Text that's too small to read shouldn't be typed in: there a click brings you closer.

### 3. More tabs in the side bar: **yes, few of them**

**Overview, Folders, Problems, Changes, Notes.** No tab for each tool: people have questions, not tools. A test result or an error belongs on the box
it's about.

### 4. It keeps up by itself: **yes, and first**

Measured: rust-analyzer answers within about 20 ms after a letter, if it stays open. The price is 1 to 3 GB of memory for each open project.
Today Strata starts it cold every time, and that's probably most of the waiting. How fast the whole thing gets still has to be built and measured.

### 5. A `.strata` file: **yes, with a line down the middle**

- **Shared, in the project:** your notes. One per line and sorted, so git can merge them. In 300 made-up merges, today's format conflicted every time. One per line still did 190 times, and never with one extra git setting (`merge=union`), but then a note that two people changed can be in there twice.
- **Personal, unless you say otherwise:** where your boxes are. Otherwise two people keep moving each other's boxes.
- **Never commands in it.** Opening somebody's project must not run something because of that file.

It also solves a weak spot of today: your notes only fit a project at the same path.

### 6. One history: **one list, but Ctrl Z looks at where you are**

One Ctrl Z for everything can change something far away that you don't see. **Proposal:** while you type, it undoes in that file. On the map it undoes the
last thing, whatever it was, and flies there first. A rename in 40 files is one step.

### 7. Refactoring: **the best reason to use Strata**

You're right that this needs no AI. Renaming works well today, but not "never think about it again": in our test a name inside a macro stayed
behind and the build broke. Worse, it can compile and quietly call *another* function. What makes it safe:

1. rust-analyzer finds the places.
2. Strata looks for what it forgets: macros, links in comments, names that are taken already.
3. **Ask where every name leads, before and after, and compare.** A first test caught all three quiet mistakes we made on purpose. No Rust tool we found does this.
4. `cargo check` on a copy. Then all of it or nothing, and one Ctrl Z takes it back.

Moving code to another folder or file is something we'd write ourselves. **Proposal:** dragging on the *map* only moves the picture, as it does now. Dragging in the
**Folders** tab really moves the file, with its `mod` lines and `use` paths. Then nobody changes code by accident.

### 8. See the borrow checker: **yes, and your picture is half right**

What fits: borrows live *inside* each other, like you wrote. What doesn't: a borrow ends at its **last use**, not at a `}`. In your file `second`
ends on line 15, before `fourth` needs it gone on line 19. A loop leaves holes in it, and two shared borrows can overlap without one being inside the other. So: bars beside the code, not boxes
around it.

```
                                            first  through first
 6  let mut first = &mut name;               ┏
 9  let second = &first;                     ·  ┌ second
12  let third = &first;                      ·  │  ┌ third
13  println!("{}", third);                   ·  │  └
15  println!("{}", second);                  ·  └
19  let fourth = &mut first;                 ·  ┏ fourth
21  println!("{}", fourth);                  ·  ┗
24  first.push_str(" Juice");                ┃
32  println!("{}", first);                   ┗
```

`┃` can change it, `│` only reads, and `·` means `first` sleeps while something borrowed from it is awake.

- **First, for errors:** borrowed here, trouble here, still needed here. `cargo check` says all three, on normal Rust.
- **Then these bars,** for one variable you click. That needs an unofficial switch of the compiler: tried and it works, but it can change
  with any Rust version. If Strata can't read it, it shows nothing. A wrong picture is worse than none.

## What else is worth it

- **All places of one error at once.** "Expected because of *this*" is often in another file. Lit up on the map, with lines between them.
- **A list you can type in:** every use of `Cart` on one page, each one editable. The most loved idea in the editors we looked at.
- **Run a test at its box,** and the box turns green or red.
- **"Why is cargo building this again?"** drawn on your crates. In a survey, 23 % call not knowing that a big problem.

## What we leave out

A debugger and a terminal of our own (one key opens your editor, as now), plugins, a minimap, an AI, health scores, animations that explain nothing, and every borrow
in a file at once.

## The steps

| | Step | What you get, even if we stop there |
|---|---|---|
| 1 | **Keeps up by itself.** rust-analyzer stays open, and boxes survive broken code | no more "click to resync" |
| 2 | **Problems on the map,** every place of one error, and the first borrow drawing | Strata next to your editor explains what the compiler means |
| 3 | **`.strata` in the project** | notes that travel with the code |
| 4 | **The plain text, and typing in it.** Saving, undo, completion, find. **By far the biggest step** | small changes without leaving Strata |
| 5 | **Rename that proves itself** | the first thing here that's better than VS Code |
| 6 | **Typing in the divided view,** and the list you can type in | your "edit from any view" |
| 7 | **Moving files and functions** in the Folders tab | what only RustRover has, and safer |
| 8 | **The borrow bars,** and tests on their boxes | |

Steps 1 and 2 never write into a project, so they can't break anything. From step 3 on Strata writes files, and that's a promise: never lose a letter.

After step 4, write Strata in Strata for a while. If you keep going back to your editor, we'll know why, and that decides the rest.

## Decided

These were open questions. The answers are in `ROADMAP.md`, and where they differ from the text above, the roadmap counts:

- Strata becomes the editor. It isn't a helper next to another one.
- Moving a box into another box on the map really moves the code, after a clear warning. Not only in the Folders tab.
- Ctrl Z is one for everything, and says what it undid.
- "Smart crate usage" means that `mod`, `use` and `super::` follow when files or folders move. Not turning folders into crates.
- Still open: a licence for Strata.
