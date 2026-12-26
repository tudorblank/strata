# Roadmap

Strata becomes a **map you can write in**: a full text editor for Rust and a spatial view of the same code, in one.
One step at a time. A step is done when it works on several real projects, can't lose anything, and its tests are there. Then the next one starts.

What each feature is and where the idea comes from: `FEATURES.md`. Why: `PROPOSAL.md` and `research/`.

## Decided

1. **Strata becomes the editor.** No plugin for other editors, no bridge to them. Until it's stable, use whatever you like next to it.
2. **First click selects, the second one opens.** A folder, type or function opens on the map, with everything in it. A `.rs` file opens as plain text. An animation shows
   that you go from the map into the text, and back.
3. **The map can do what the Folders tab can do.** Move a file's box into another folder's box and the file really moves, and the code follows.
   - Moving a box *inside* the box it's in only arranges the picture, as now.
   - Drag it *over another box*, and it's a real move. That box lights up, and says what's about to happen: "Move `cart.rs` to `shop/`? 12 places in 5 files change". Nothing happens before you say yes.
4. **One Ctrl Z for everything:** text, notes, boxes, renames, moved files. Every action has a name. Undo one, and a small message at the top right says what it
   was and where: "Undone: deleted a line in `cart.rs`".
5. **Code follows files.** Move or rename a file or folder, and `mod` lines, `mod.rs`, `use`, `super::` and `crate::` are corrected everywhere. Turning a folder into a crate isn't part of it.
6. **Rust's own tools are the source of truth.** No AI, no guessing. What Strata can't know, it says.
7. **No bloat.** A terminal and a debugger come much later, when the rest is mature.

## The steps

### Step 1: it keeps up by itself (done)
You change the code anywhere, and the map follows. No "click to resync".
- rust-analyzer stays open, and Strata only asks about what changed.
- Code that's broken for a moment (you're typing) doesn't take boxes away. Only the piece that's broken is marked.
- **Done when:** a change inside a function is on the map within a second, also in a big project, and the map that was updated is *exactly* the map you'd get by reading everything again.
- **Measured:** from saving to seeing it 0.3 s in mini-redis, 0.5 s in ripgrep, 1 s in tokio.

### Step 2: problems on the map (done)
- Errors and warnings from the compiler, on the box and the line they're about, visible from far away.
- Click one: *every* place it talks about lights up, with lines between them and the compiler's own words.
- The first borrow drawing: borrowed here, trouble here, still needed here.
- A Problems tab, and the compiler's long explanation folded in.
- **Done when:** you understand an error about two files without opening either of them.
- **How it went:** `cargo check` runs next to the map, 0.4 s after a save in mini-redis. 98 random mistakes in two projects: every mark was on exactly
  the right letters. Four healthy projects: no false alarm. Benchmarks that need nightly Rust would have been two, so those are said in words.
- **Left for later:** Clippy, and a button that does what the compiler suggests (that needs step 4, writing in files).

### Step 3: the `.strata` file
- Notes live in the project, in a format git can merge. Where your boxes are stays personal, unless you share it.
- Tabs in the side bar: Overview, Folders, Problems, Changes, Notes.
- **Done when:** somebody else opens the project and sees your notes.
- The first step that writes in a project. From here on, never losing anything comes before everything else.

### Step 4: the text (by far the biggest)
Small parts, in this order. Each one is tested before the next:
1. A `.rs` file as plain text, still only to read. With the animation from the map into the text and back.
2. Typing: cursor, selecting, copy and paste, several cursors, letters from all languages.
3. Saving without ever losing a letter. A file that changed on disk while you were typing. What you typed is still there after a crash.
4. The one history, with names and messages.
5. Find and replace, in a file and everywhere. Go to anything by keyboard.
6. Completion, colors, what a thing is (hover), quick fixes, `use` lines by themselves, format on save.
- **Done when:** you can work on Strata in Strata for a day.

### Step 5: a rename that proves itself
- Type over a name, and it changes everywhere. Also in macros and links in comments, where rust-analyzer stops.
- Before and after, Strata asks where every name leads. Something leads elsewhere now? Then it says so, and does nothing.
- All of it or nothing, and one Ctrl Z.

### Step 6: typing on the map
- The cursor works right in the box of a function, in the divided view.
- A list you can type in: every use of something on one page.
- New files, folders and functions, from the map.

### Step 7: moving code
- Files and folders first: drag them on the map or in the Folders tab.
- Then functions and types, to another file.
- With the same proof as step 5, and the change shown on the map before it happens.

### Step 8: understanding
- Borrow bars for the variable you click.
- Run a test at its box: green or red.
- "Why is cargo building this again?" on your crates.

### Much later
Terminal, debugger, git actions, Vim keys, the last map at once when you open a project.

## Rules for every step

- **Good parts first.** Things that later steps need (one text per file, one place that changes files, one history) are built once, on their own, with tests.
- **A quick answer has to be the right answer.** Whatever Strata updates in part is compared with doing all of it again, on real projects, with random changes.
- **Any Rust project.** Tried on at least five, small and big.
- **Never crash, never lose a letter.** In doubt Strata keeps the old one and says so.
