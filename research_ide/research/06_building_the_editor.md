# 06. Building the editor

How to turn a read-only map into something you can type in, without losing text, boxes or speed.

Looked up in December 2026. Words used below:

- **checked**: read on the page itself, in the source, or measured here.
- **claimed**: somebody says so, nobody here tested it.
- **not found**: looked for it, no good source.

## 1. How Strata does it now

Read from its own source.

| What | Now | What that means for an editor |
|---|---|---|
| Reading a file (`files.rs`) | `cargo metadata`, then follows each `mod`, reads the file from disk, `syn::parse_file` | Text only comes from the disk. An unsaved text has no place yet |
| Broken code | `syn` gives one error and no tree. The file goes in `broken`, all of it | One missing `)` and all boxes of that file are gone. Fine for a map you read, impossible while typing |
| Links (`links.rs`) | Starts rust-analyzer, opens every file, asks for all colored words, then "where is this defined" for every name. Then closes it | Every sync is a cold start. That's most of the 2 to 11 seconds |
| Changes on disk (`reader.rs`) | Every second: all paths, sizes and times into one hash. Different? Then all contents | It knows *that* something changed, not *what*. No `notify` |
| Places (`layout.rs`) | The key of a box is names: `src/a.rs/Shop/impl Shop`. Moved boxes are kept by name | Survives any change of the inside. Doesn't survive a rename or a move |
| Undo (`app.rs`) | 60 steps. Each one is a whole copy of all moved boxes and all notes | Works for this. Not for text, and not across files |
| Typing (`sticky.rs`) | `Vec<char>`, one cursor, "everything selected" or nothing | Moves by code point, not by what you see as one letter. No selection of a part |
| Letters (`fonts.rs`) | swash, one text at a time, falls back per letter, results kept by text | Good base. No right-to-left, no color emoji |
| IME (`window.rs`) | Takes the finished text (`Ime::Commit`). The half-made text (`Preedit`) isn't drawn | You can type Japanese in a note, but don't see it until it's done |
| Saving its own file (`places.rs`) | writes `x.new`, renames it | Right idea. For somebody's source code it needs more, see part 5 |

So the two things that have to change first: **a reader that never gives up on broken code**, and **rust-analyzer that stays open**.

## 2. The text: is a rope needed?

**For files of 1,000 to 20,000 lines: no, not for speed.** Measured here (Ryzen 9 5950X, one plain `String`, rustc 1.100 -O, typing one letter
2,000 times in the middle):

| File | One letter, average | Worst | Find all line starts again | Only move the line starts below it | Copy it all |
|---|---|---|---|---|---|
| 1,000 lines, 61 KB | 0.3 µs | 2 µs | 24 µs | 0.1 µs | 2 µs |
| 5,000 lines, 299 KB | 1.8 µs | 10 µs | 106 µs | 0.4 µs | 10 µs |
| 20,000 lines, 1.2 MB | 7.5 µs | 21 µs | 426 µs | 1.2 µs | 46 µs |
| 100,000 lines, 6 MB | 40 µs | 190 µs | 2.1 ms | 5.5 µs | 146 µs |

One frame at 144 Hz is 6,900 µs. The text is never the slow part here; parsing, coloring and drawing are.

What others say and chose:

| Who | What | Why, in their words |
|---|---|---|
| VS Code | Was a list of lines, since 2018 a piece tree | One 35 MB file with 13.7 million lines took about 20 times its size in memory. On *small* files the old list of lines was the faster one. And their lesson: they tuned insert and delete, but the hot one was "give me line n" (checked) https://code.visualstudio.com/blogs/2018/03/23/text-buffer-reimplementation |
| Zed | A rope that's really a B+ tree with sums ("SumTree"), pieces of up to 128 letters | Not raw speed: snapshots. Asked about using it from several threads at once: "it matters more than any of that other stuff". Coloring reads an old copy in the background while you type on (checked, April 2024) https://zed.dev/blog/zed-decoded-rope-sumtree |
| Helix | `ropey` | Cheap copies. Its core is modelled on CodeMirror 6: every edit is a transaction, and cursors and marks are moved *through* it (checked) https://github.com/helix-editor/helix/blob/master/docs/architecture.md |
| Gap buffer or rope? | Test of 2023 | "Gap buffers are better for searching and memory usage, but ropes are better at non-local editing patterns". Searching 1 GB: 35 ms in a gap buffer, 250 ms in the fastest rope. In recorded real editing all but `ropey` were about equal (checked) https://coredumped.dev/2023/08/09/text-showdown-gap-buffers-vs-ropes/ |
| `crop` | Its own table, recorded editing of a real Rust file | String 13.4 ms, ropey 8.0, jumprope 2.9, crop 2.7, for the *whole* recording. On one smaller recording String even beats ropey (claimed, by crop's author) https://github.com/nomad/crop |

So a rope is about **cheap copies for other threads** and **files of many megabytes**. A copy of a 5,000-line `String` is 10 µs, so Strata gets
the first one for free with `Arc<str>` or a `String` that's copied once per change.

**The choice**: a small type of our own, `Text`, with a `String`, the line starts and a version number. Only three ways in: replace a range,
give me line n, give me a copy. If a 100,000-line generated file ever hurts, `ropey` or `crop` (both MIT) goes behind the same three.
`sticky.rs` has a `Vec<char>` now: 4 bytes per letter and other positions than rust-analyzer and syn use. For code, count in bytes.

## 3. Parsing while the code is broken

rust-analyzer's own reader never fails: it always gives a tree *and* a list of mistakes. That's a rule of its design (checked):
"parsing never fails, the parser produces `(T, Vec<Error>)` rather than `Result<T, Error>`"
https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/architecture.md

Tried here with the rust-analyzer that Strata already uses (0.3.3162, `rust-analyzer symbols`, reads text and lists what's in it). A 230-line
file with 129 names in it (functions, types, members, variables). One mistake put in the middle of one function:

| What you typed | Names lost |
|---|---|
| `let x = self.` | none |
| `foo(` never closed | 1 variable of that function |
| `if x {` never closed | none |
| one `}` too many | 4 variables of that function |
| removed the `{` of the function | 4 variables of that function |
| removed the name of the function | that function only |
| `fn ne` (a new one, half typed) | none, and the new one is there already |
| `"abc` never closed | **54: everything below it** |
| `/*` never closed | **54: everything below it** |

So brackets are no problem, but **an open string or comment eats the rest of the file**. That has to be solved apart from the parser.

Whole-file speed, same program, starting it included: 1,391 lines (80 KB) 6 ms, 19,474 lines (1.1 MB) 50 ms. Starting it alone is 2 ms.

Other ways to read broken code:

| | Good | Bad |
|---|---|---|
| `ra_ap_syntax` 0.0.373 (21 Dec 2026, MIT or Apache) https://crates.io/crates/ra_ap_syntax | The same reader as rust-analyzer, so the boxes and the links agree about what a function is. Never fails. Keeps every space and comment | New version every week, no promise that it stays the same: pin it. Its tree isn't syn's, so `outline.rs` and everything that walks syn's tree (`calls`, `when`, `given`, `uses`, `holds`, `fails`) would have to be rewritten or keep reading only code that parses |
| `tree-sitter` 0.27.3 + `tree-sitter-rust` 0.24.2 (MIT) https://crates.io/crates/tree-sitter-rust | Only redoes what changed, has colors with it. Zed and Helix use it | C code, a second opinion about Rust next to rust-analyzer's, looser about what's right |
| `syn` 2 (now) | Already there, very precise | One mistake and there's nothing. By design |

Redoing only a part isn't needed. One of rust-analyzer's first authors: "Incremental parsing is nice, but not mandatory. rust-analyzer and most IntelliJ
parsers re-parse the whole file on every change" (2021, checked) https://news.ycombinator.com/item?id=29328351 . The `reparse` it has does two cheap
cases: one word changed, or only the nearest `{ }` around the change, and that only if its brackets still match; else all of it (checked)
https://github.com/rust-lang/rust-analyzer/blob/master/crates/syntax/src/parsing/reparsing.rs

### What keeps a box in place while its text is broken

**Not found**: a description of how others solve this for boxes on a map. What follows is put together from the parts above:

1. **The text owns the box, not the parser.** Each box has a start and an end in the file. Every edit moves them, the way Helix moves cursors through a
   transaction: typing inside makes the box longer, typing above pushes it down. That works with any text, broken or not.
2. **The parser only proposes.** After each change it reads the whole file (a few ms) and gives a new list. Match it with the old one: same
   kind and name and owner first, then the same place.
3. **A box in the list is updated. A new one is added. One that's missing is not removed yet**: is the file broken? Then it keeps its place and its last
   good title, and only looks a bit different ("doesn't parse"). It goes when the file has no mistakes and it still isn't there, or when its text is gone.
4. **The open string and the open comment**: did more than, say, a few boxes *below* the cursor vanish in one keystroke? Then that's no edit, that's a quote.
   Keep everything outside the box you're typing in as it was. Easier still: first try to read only the box you're in, with its old start and end. Only if that
   works or you leave the box, read the file. Closing quotes by itself while typing (`"` gives `""`) avoids most of it.
5. **Never move the map while somebody types.** The box you're in may grow; the ones around it make room after a pause (say 0.3 to 0.5 s) or when you leave.
   The numbers are a guess and need trying.

## 4. Reading again, but only what changed

What rust-analyzer does (checked, same architecture page): "typing inside a function's body never invalidates global derived data". It keeps a short summary per
file (names, signatures, no insides) that stays equal when only an inside changes. If a step gives the same result as before, everything after it is left
alone ("early cutoff"). And libraries get a mark "hardly ever changes", which saved it about 300 ms of checking on *every* keystroke
https://rust-analyzer.github.io/blog/2023/07/24/durable-incrementality.html

Its other lesson: "it's not the incrementality that makes an IDE fast. Rather, it's laziness": don't work out what nobody looks at.
https://rust-analyzer.github.io/blog/2020/07/20/three-architectures-for-responsive-ide.html

For Strata, three kinds of change. Compare the new list of pieces of that file with the old one, piece by piece:

| What changed | Do again | Leave alone |
|---|---|---|
| Only the inside of one function | Its colors, its links *out*, what it calls, where it can crash. Move the line numbers of everything below it in that file | Every other file, all boxes, who uses it |
| A signature, a member, a derive | That, plus: ask again for every piece that uses it, or could (in Strata: who points to it now) | Files that don't use it |
| A name added, removed or renamed; `use`; `mod`; a macro; an `impl` | The links of files that can see it. A name that was unknown can be known now, and the other way round. A glob (`use x::*`) can be anywhere | Boxes in other files |
| `Cargo.toml`, a feature, build.rs, a proc macro, rust-toolchain | All of it | The places of boxes |
| A new file nobody mentions | Nothing: it isn't in the project until there's a `mod` for it. Offer to write that line | |

**No salsa needed in Strata.** It's a way to do this in general, for a compiler. Strata has about four steps, and a hash per piece (signature and inside apart)
does it. Let rust-analyzer do its own part: send it `didChange` and ask again for the files that count.

**rust-analyzer has to stay open**, or every sync is the 2 to 11 seconds again. That costs the 1 to 3 GB per project that Strata now gives back. So: open while
you edit, close it for projects in other tabs after a while. It had no cache on disk
(https://github.com/rust-lang/rust-analyzer/issues/4712). In March 2025 its people said a new salsa makes one possible soon (claimed, https://www.reddit.com/r/rust/comments/1jbyunp/call_for_testing_rustanalyzer/ ,
read only as a search result). Whether it's there now: **not found**.

**A cache of our own** pays off at the start: save the map with a hash per file, show it at once, and read what's different behind it. Say so on the
screen ("from last time, checking"), or an old arrow is a lie. The key needs the version of Strata, rustc and rust-analyzer, Cargo.lock and the features.

### Noticing changes on disk

`notify` 9.0.1 (19 Dec 2026, CC0) is what everybody uses. Its own page is honest about it (checked) https://docs.rs/notify/9.0.1/notify/ :

- Network folders (NFS) may never say anything. In WSL2, neither do changes that Windows programs make. Then look every few seconds instead (`PollWatcher`).
- "Some truncate the file on save, some create a new one and replace the old one". Watch a file itself and you lose it after the first save.
  **Watch the folder.**
- Windows may say nothing at all when a folder is renamed.

What to do with that: an event only means "look there". Collect events, wait until it's quiet, then compare size, time and contents as `Seen` does already. Zed
waits 100 ms (`FS_WATCH_LATENCY`, checked) https://github.com/zed-industries/zed/blob/main/crates/worktree/src/worktree.rs . Keep a slow look (every 10 to 30 s,
and when the window gets the focus back) for everything the events missed. The one-second look of today works on every disk; for a small project it's not
even bad.

**git checkout** changes hundreds of files in a moment. As long as `.git/index.lock` is there git is busy: wait. Then read all of it in one go, as one sync, not 300.

### The file changed on disk, and you have unsaved text

- Nothing unsaved? Take the new one, quietly, and *as one step you can undo*. Zed does that: it reads the file, works out the difference with what's open, and applies
  only that, so your cursor stays where it was (checked, `reload_impl`) https://github.com/zed-industries/zed/blob/main/crates/language/src/buffer.rs
- Something unsaved? Zed marks it as a conflict: newer on disk *and* unsaved edits. Helix doesn't save: "file modified by an external process, use :w! to overwrite"
  (checked) https://github.com/helix-editor/helix/blob/master/helix-view/src/document.rs
- Strata can do better, because git's way fits here: there are three texts (how it was when you opened it, yours, the one on disk). Different places? Put them together, and
  say so. The same place? Show both on that one box and let the user pick. Never choose silently.

## 5. Writing somebody's file without ever losing it

Two ways, and both have a hole:

| | How | The hole |
|---|---|---|
| Write over it | Empty the file, write. Zed does this for normal saves: `File::create` and then piece by piece, no flush to disk (checked, `save` in `fs.rs`, Dec 2026) https://github.com/zed-industries/zed/blob/main/crates/fs/src/fs.rs | Power gone or disk full in the middle: half a file |
| New one next to it, then rename | `tempfile` + `persist` | It's another file now: a symbolic link becomes a normal file, a hard link is broken, permissions and owner can be lost, some watchers get confused |

Helix does a third (on by default as `atomic-save`; docs: it "prevents data loss if the editor is interrupted while writing the file, but may confuse some file watching/hot reloading
programs" https://docs.helix-editor.com/editor.html). Read in its source: follow the link; read-only? stop; put the old file aside in the same folder (rename, or a copy if
it's a hard link or a symbolic link); write; `fsync`, and don't mind network drives that can't; went wrong? put the old one back; went well? copy the permissions, remove the old one.
VS Code refuses the rename way for symbolic links (checked, `diskFileSystemProvider.ts`)
https://github.com/microsoft/vscode/blob/main/src/vs/platform/files/node/diskFileSystemProvider.ts . Sublime Text's users lost links and permissions with it
https://forum.sublimetext.com/t/bug-atomic-save-breaks-symbolic-links/29185

What Strata should do:

1. Follow links to the real file. Look if it's still the one you read (time, size, and if in doubt the contents). If not: part 4.
2. First put the unsaved text in Strata's own folder. That's the net under all of this, also when the program crashes.
3. Normal file with one name: a new file in the same folder, the same permissions, write, `sync_all`, rename. Hard link, or no right to make a file in that folder: write over it.
4. **Give back what you got**: the same line ends (`\r\n` or `\n`: count them when you read), the same BOM, the last empty line or none. Never clean up spaces nobody asked for: that's
   noise in git. Not UTF-8? Rust code has to be, so open it read-only and say why.
5. Remember what you wrote, so the watcher doesn't think somebody else did.
6. Saving many files (a rename): prepare all new files first, then rename them one after the other. If one fails, say which. A disk can't do forty files as one step.

**Keep unsaved text for the next time**, like Strata does with notes and VS Code calls "hot exit" https://code.visualstudio.com/docs/editing/codebasics

## 6. One undo for everything

What the others do (all checked in the source unless it says otherwise):

| | |
|---|---|
| Zed | One list per file. Typing within 300 ms of the last letter is the same step (`group_interval`) https://github.com/zed-industries/zed/blob/main/crates/text/src/text.rs |
| Helix | Per file, a tree: undo and type something else, and the old branch is still there. Each step has the change and its opposite, and the time, so `:earlier 5m` works. "Currently unbounded" https://github.com/helix-editor/helix/blob/master/helix-core/src/history.rs |
| VS Code, text | One list per file, and a rename is one step that's *in the list of each file*. Undo asks: "Undo in 40 Files", "Undo this File" or cancel (since February 2020) https://code.visualstudio.com/updates/v1_43#_undo-textual-edits-across-multiple-files |
| VS Code, a file changed since | Is the rename not the last step anymore in every file? Then "Could not undo '...' across all files because changes were made to ...", the step is cut in pieces, one per file, and only this file goes back https://github.com/microsoft/vscode/blob/main/src/vs/platform/undoRedo/common/undoRedoService.ts |
| VS Code, files | Renaming and deleting files has *another* list, and the focus decides which one you get (since November 2020) https://code.visualstudio.com/updates/v1_52 |

So the most used editor never made one list of everything. It isn't that it's hard to store. The trouble is what you expect: you're typing in file A, press Ctrl Z, and something you don't see
in file B jumps back. On a map that's worse, and also better: Strata can *show* where it happens.

**A plan that fits** "text, notes and boxes in one history":

- One list, in order of time. A step has a name ("typed in `Cart::pay`", "moved `cart.rs`", "renamed `total` in 12 files"), where it was, and a list of small changes: replace this text in
  that file, this box from here to there, this note from this to that. Each knows its own opposite. Not a copy of everything, like the 60 steps of today: with text that's too much.
- **Ctrl Z while you're typing in a box**: the last step *of that file*. **Ctrl Z on the map**: the last step of all. And if that's not on your screen, the camera shows it first, and the second press
  undoes it. One list, two ways to walk through it.
- Letters are one step until you stop (0.3 to 0.5 s), move the cursor, press Enter or go elsewhere. Pasting is a step of its own.
- Undoing a step in the middle: move its place through everything that came after in that file. The same words still there? Undo it. Changed since? Leave that place alone and say so.
- **A rename across 40 files** is one step with 40 texts. 38 untouched, 2 typed in elsewhere: 40 undone. 2 typed in *at that word*: 38 undone, 2 shown. Never all or nothing without a word, and never silently half.
- A file that changed on disk (git, another editor) is a step too: "changed outside Strata". So undo never jumps over it blindly.
- Moving or deleting a file: `mod` lines and the file in one step. Keep what you delete in Strata's own folder until the project closes, or use the `trash` crate (MIT).
- A tree isn't worth it at first. What people miss is "I undid too much and then typed something". Keep that branch in the history page and don't add keys for it.

rust-analyzer gives a rename as a list of edits per file, with file renames in it (`WorkspaceEdit`), so one answer is one step. Put it in the *open texts*, not on the disk.

Two more ideas worth stealing:

- **Emacs**: select a piece of text, and undo only undoes the last change *in that piece* (checked) https://www.gnu.org/software/emacs/manual/html_node/emacs/Undo.html .
  On a map that's "undo in this function": the box is the selection.
- **Vim** can keep undo after closing, with a hash of the file next to it. File changed since? Then it ignores that history, "to prevent corruption" (checked)
  https://vimhelp.org/undo.txt.html#undo-persistence . VS Code does the same check when you open a closed file again.

## 7. Letters, keys and languages

What makes typing hard isn't the letters, it's the edges. From somebody who built text fields: the cursor that jumps sideways when going up and down, one place in the text with two
places on the screen (where a long line wraps), emoji made of several parts, a selection that looks like one piece and isn't (right-to-left), and input methods that change
your text at the same time as you (checked) https://lord.io/text-editing-hates-you-too/

| | What winit and the crates give | What Strata has to add |
|---|---|---|
| Dead keys, accents, Chinese, Japanese | `Ime::Preedit` (not finished, with where its cursor is) and `Ime::Commit`. Some systems send *dead keys* that way too, so this isn't only for Asia (checked) https://docs.rs/winit/0.30.13/winit/event/enum.Ime.html | Draw the unfinished text at the cursor, underlined, outside undo, the file and rust-analyzer. Strata allows IME only while typing: right. Zed's Linux version had no dead keys on US International for a while https://github.com/zed-industries/zed/issues/9207 (closed) |
| Copy and paste | `arboard` 3.7 (MIT or Apache), already in use | Cut, copy of a part, a whole line when nothing is selected, `\r\n` from outside. On Linux there's a second clipboard, the middle mouse button |
| One step left | `unicode-segmentation` 1.14 (MIT or Apache): what people see as one letter, and words | Everywhere `cursor - 1` is now. rustc allows names like `größe` and strings with any emoji |
| Wide letters | The font says how wide | Never count columns to know where something is. Measure. Strata does that already |
| A font without that letter | Strata's own `face_for`, letter by letter | Look per *visible letter*, not per code point, or a flag or a family becomes separate parts. swash can also do color emoji; Strata only asks for outlines |
| Arabic, Hebrew | `unicode-bidi`, or `cosmic-text` which does it all | In code it's comments and strings. Also a safety thing: invisible characters that turn the order around can hide code. rustc warns about them; **show them** as a mark |
| Screen readers | `accesskit` 0.25 with `accesskit_winit` 0.34: Windows, macOS, Linux; does text fields of one and more lines, not yet rich text (checked) https://github.com/AccessKit/accesskit | A second, invisible tree with what's on the screen. A map is hard to say out loud, but a file, a list and a search box aren't. Leave room for it; the start is: everything has a name, and everything works with keys |

**Keep our own drawing, or take `cosmic-text` / `parley`?** Keep it for code.

- `cosmic-text` 0.19 (MIT or Apache) does shaping, right-to-left, fallback, selecting and editing, and draws with swash too. On its own list wrapping with
  indentation, *no wrapping* and copy/paste weren't ticked (checked, December 2026) https://github.com/pop-os/cosmic-text . `parley` 0.14 is the newer one, with an editor part and AccessKit
  https://github.com/linebender/parley
- Strata's letters are already on the graphics card's sheet, with zooming to a sixteenth of a pixel. Code is one size, one font, one line high, hardly ever wrapped: the easy case. What's missing
  is a short list: a selection, visible letters, unfinished text, several cursors perhaps.
- Taking one of them means: every zoom step goes through its layout, and two caches of letters.
- Right-to-left inside a line is the one part to borrow (`unicode-bidi`) and not to write.

**While you type at a small zoom**: letters under about 9 pixels can't be edited. Editing "in any view" means the box you type in opens at a size you can read, like sticky notes do now
(`size.max(0.9)`).

## 8. The .strata file

How others do it:

| | Where | Lesson |
|---|---|---|
| JetBrains `.idea/` | A folder in the project, shared and personal things in one | Their own docs: it holds settings "that should not be placed under version control" *and* ones "normally shared". `workspace.xml` is put in `.gitignore` by itself (checked) https://www.jetbrains.com/help/idea/configure-project-settings.html . People have been asking for years which of its files belong in git. **Don't mix the two** |
| VS Code `.vscode/` | Settings, tasks and how to debug, shared. Where you were and what's open: outside the project | Clean split. But shared settings with paths of programs in them became a way in for attackers, see below https://code.visualstudio.com/docs/editing/workspaces/workspace-trust |
| Obsidian `.canvas` | One JSON, a list of boxes with `x`, `y`, `width`, `height` in whole pixels, each with an `id` (checked) https://github.com/obsidianmd/jsoncanvas/blob/main/spec/1.0.md | Open and simple. The order of the list says what's on top, so moving something to the front changes the order: bad for git |
| CodeTour `.tours/` | Steps tied to a file and a line, or to a pattern | Line numbers drift, and people ask how to make a step "sticky". A pattern is the answer, as long as those words stay https://github.com/microsoft/codetour/issues/126 |
| Hypothesis (notes on web pages) | Each note keeps the exact words, 32 letters before and 32 after, and the place | Tried in this order: exact place, place in the text, words around it, the words alone (checked) https://web.hypothes.is/blog/fuzzy-anchoring/ . **Not found**: how often that works |

### Shared or personal?

| Shared, in the project | Personal, in Strata's own folder |
|---|---|
| Notes you want others to see, tours, arrows the code doesn't show, rules (`never utils -> *`) | Where you are, what's open, what you've read, zoom, folds, unsaved text, undo, the cache |
| Box places, *if you say so* | Box places, normally |

Box places are the hard one. The owner wants them in the project, and for one person that's fine. In a team, two people who tidy up the map get in each other's way every time. So: `project.strata`
(or `.strata/shared` and `.strata/mine`, with `mine` in a `.gitignore` *inside* that folder, so nobody has to touch the project's own). Notes start as "mine", with one click to share.

### Two people change it at the same time

Tried here with real `git merge-file`: 60 boxes and 20 notes. Two people each move 3 boxes and add 2 notes. 300 times. In 42 of those both had moved *the same* box, so that's a real conflict:

| How it's written | Conflicts, of 300 |
|---|---|
| All JSON on one line (what Strata writes now) | 300 |
| JSON on many lines, notes in a list | 300 |
| One thing per line, new notes at the end | 300 |
| One thing per line, sorted by its key | 190 |
| The same, with an empty line between | 127 |
| Only notes in it, sorted, no places | 101 |
| Any of the last three, with `merge=union` in `.gitattributes` | 0 |

A small, made-up test, but the order is clear:

- **One thing per line and sorted isn't enough.** Git also calls it a conflict when two *neighbouring* lines change.
- `merge=union` keeps both sides' lines. Git warns: "Do not use this if you do not understand the implications" (checked) https://git-scm.com/docs/gitattributes . Here it's fine, *if* Strata reads the
  file knowing that: a key that's there twice is two opinions, and Strata asks or takes the newer one. A note somebody removed can come back. It only works when a line means something by itself: so not JSON
  with brackets around it.
- Whole numbers for places. Write only what's different from Strata's own order. And only write the file when something changed, always in the same order: else every look is a change in git.

**Format**: one line per thing, `kind  key  values`, where the text of a note is a quoted string with `\n` in it. That's TOML-like and close to what `notes/*.txt` already is
(`Cart::add = Two of the same become one line`). RON is only known in Rust. TOML with a table per box is good to read, but three lines per box conflict and mix badly under union.
First line: `strata 1`. A newer number than you know? Read it, don't write it. A line you don't know? Keep it as it is and write it back.

### A key that survives a rename

Now the key is names: `src/cart.rs/Cart/impl Cart/add`. Rename `add` and the note is homeless (it goes to the file, and says so: a good last step). Three layers:

1. **Renamed or moved in Strata**: we do it ourselves, so change the keys in the same step. In one undo with it.
2. **Changed outside**: Strata already finds "which piece was which before" in `compare.rs`. Use the same thing for keys: one gone, one new, the inside is equal or almost? It moved.
3. **What the note is about**: keep the kind, the names and a short hash of the inside in the line. And the line of code it's on, if it's on a line, with the words, never only the number.
4. Can't find it? The note goes to the closest box that's left, marked "was at `Cart::add`". Never thrown away.

No secret marks in the user's code (like `// strata:id=…`). That's dirt in somebody's file.

### Opening a stranger's project

This matters more than the format. rust-analyzer's own page: "At the moment, rust-analyzer assumes that all code is trusted" (checked) https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/security.md :
build scripts and proc macros run by default, and `.cargo/config` or `rust-toolchain.toml` can put any program in the place of `rustc`. So also just `cargo metadata`, which Strata starts first
of all, isn't harmless.

- Zed opens every new folder in "Restricted Mode": no project settings, no tasks, no language servers until you say so. Remembered per folder; you can trust a parent folder at once (checked)
  https://zed.dev/docs/worktree-trust . That came in December 2025, so late: https://zed.dev/blog/secure-by-default
- RustRover's Safe Mode: no Cargo, no rustc, no macros, you just read (checked) https://www.jetbrains.com/help/rust/project-security.html
- VS Code: no tasks, no debugging, no terminal https://code.visualstudio.com/docs/editing/workspaces/workspace-trust

For Strata: the first time you open a folder, ask once: "This runs parts of the project (build.rs, macros). Trust it?" with *Only read* as the other answer. Only read = our own reader, without
cargo and rust-analyzer: boxes and code, no links. Every new project in the same folder the same question gets boring, so offer the parent folder.
`--careful` is today's half of that: it still starts cargo and rust-analyzer.

**A `.strata` file never holds anything that can be run**: no commands, no program paths, no editor line, no settings of rust-analyzer. Only notes and numbers. Then opening one is always safe. Read it
like something from a stranger: limits on size and on numbers (Strata does that already in `repair` and `check`), paths that can't leave the project.

## 9. Run, test, terminal, debugger

From cheap to dear. What a Rust programmer needs most is also the cheapest.

**Mistakes from the compiler.** `cargo check --message-format=json` gives every message with its file, lines and suggested fix; that format is documented and made for tools
https://doc.rust-lang.org/cargo/reference/external-tools.html . rust-analyzer can run it after each save and hand over the result (`checkOnSave`; Strata switches that off now). A mark on the box where it is, the text next to it. *Small.*

**Run and test.** Start `cargo run` or `cargo test path::name`, show the output, make file names in it clickable. rust-analyzer knows which functions can be run ("runnables"). One trap: `cargo test` has no steady
machine-readable output. That's an open project goal, still "proposed" for 2026 and looking for somebody to do it https://goals.rust-lang.org/2026/libtest-json.html . `cargo-nextest` (0.9.154, MIT or Apache) has JUnit files, and a
JSON it calls experimental https://nexte.st/docs/machine-readable/libtest-json/ . Reading the plain lines (`test shop::pays ... ok`) works and needs nothing. *Small to medium.*

**A real terminal.** `alacritty_terminal` 0.26 (Apache) keeps the grid of letters and understands the control codes; it has its own way to start a shell. `portable-pty` 0.9 (MIT, from wezterm) starts one
everywhere, Windows too. Zed and Lapce both use alacritty's. You still have to draw it, with colors, wide letters, selecting, scrolling, every key as its code, resizing, and paste. How big: in Zed the two terminal
crates are 860 KB of source, around that library (measured, December 2026; tests included). There are examples for other frameworks (`egui_term`, `iced_term`), both young. *Medium to large. People already have a terminal.*

**A debugger.** You talk DAP, a protocol like LSP, with a program that does the work: `codelldb` (MIT, knows Rust's types best) or `lldb-dap` (part of LLVM; its page doesn't mention Rust https://lldb.llvm.org/use/lldbdap.html ).
Showing `Vec`, `Option` and enums well is the weak spot. It depends on scripts that come with rustc, with known holes, on Windows most of all https://rustc-dev-guide.rust-lang.org/debuginfo/lldb-visualizers.html

- Zed's: "8 months of development, 977 commits, and 25k+ lines of code", with three named authors and a volunteer who did much of the work, *on top of* a finished editor (checked) https://zed.dev/blog/debugger .
  "Over 70 DAP implementations, each with its own quirks"
- Helix's is still called "experimental" in its own list of keys (checked) https://docs.helix-editor.com/keymap.html
- The Rust crates for DAP are thin: `dap` hasn't had a release since 2023, `dap-types` is at 0.0.1 from 2024. The messages are simple JSON; Strata's own LSP code is nearly what's needed.

*Large.* But a small part of it could be the best thing on a map: "it stopped here", with the call stack as a lit way through the boxes. Later, and only for that.

## 10. What it really costs

| | Started | When its makers could work in it | People | Now |
|---|---|---|---|---|
| **Zed** | An older try in 2018. "Started over with an empty repo" in 2019, the base "beginning to take shape" that fall. As a company from early 2021 | March 2022: "we spent the next year building the minimal features we needed to code in Zed full-time" (checked) https://zed.dev/blog/this-week-at-zed-1 | 3 very experienced people, full time, for that year. Later a company with $42M behind it https://zed.dev/blog/sequoia-backs-zed | 1.0 on 29 April 2026: "five years", over a million lines (checked) https://zed.dev/blog/zed-1-0 . About 2,500 people in its history |
| **Helix** | June 2020 | First release I found: 0.0.2, May 2021. When it became good enough every day: **not found** | One person started it, about 1,400 since. Free time | 25.07.1 (July 2025) is the last release, work goes on. Not 1.0. A terminal program, so no letters or windows to draw |
| **Lapce** | February 2018 | First release 0.0.1, October 2021 | Mostly one: 2,805 changes, the next one 380 | 0.4.6 (January 2026). A contributor in November 2025: "Lapce has not had a lot of love in the last year or so"; nobody answered https://github.com/lapce/lapce/discussions/3839 |
| **xi** | April 2016 | Not found | One person started it, with volunteers | Its maker looked back on it in June 2020; last change on GitHub March 2024. See below |

(Dates of repositories and releases, and numbers of people: GitHub, 26 December 2026. "People" also counts everyone who fixed one typo.)

**What xi's maker wrote afterwards** (checked) https://raphlinus.github.io/xi/2020/06/27/xi-retrospective.html is the best page to read before starting:

- "I now firmly believe that the process separation between front-end and core was not a good idea." Everything that had to wait for something else became months of work: word wrap, scrolling.
- It spent its "novelty points" on too many new things at once, and was "optimized for learning rather than shipping".

So:

- **The honest number for "an editor you want to use all day" is years, for a few good people.** Not because of the text. Because of the thousand small things: multiple cursors, indenting, search in all files, git, settings, a file that isn't Rust,
  a keyboard from another country.
- Strata has a real head start on some of it: a window, letters, a camera, rust-analyzer, search, git compare. And it can leave a lot out: one language, no plugins, no remote, no collaboration, no AI assistants inside.
- Its novelty is the map. So be dull everywhere else: `String`, one process, known crates.
- **There's a much cheaper thing right in front of it**: a map where you can make a *small* change in the box you're looking at, rename, and move a function. That's worth having the day it works, with the other editor still open next to it.
  An IDE that has 80% isn't.

## 11. Licences

From crates.io and the files themselves, 26 December 2026. "Fine" = you can use it in a closed or an open program, if you ship the licence text along. This isn't legal advice.

| | Licence | |
|---|---|---|
| `ropey`, `crop`, `tree-sitter`, `tree-sitter-rust`, `portable-pty`, `trash`, `syntect`, codelldb | MIT | Fine |
| `ra_ap_*`, `rowan`, `unicode-segmentation`, `unicode-bidi`, `cosmic-text`, `parley`, `swash`, `accesskit`, `tempfile`, `arboard`, `toml_edit`, `undo`, `cargo-nextest` | MIT or Apache-2.0 | Fine |
| `alacritty_terminal`, `accesskit_winit`, `winit`, `similar`, `imara-diff` | Apache-2.0 | Fine. Mixes with GPL 3, not with GPL 2 |
| `notify` 9 | CC0 | Fine |
| `atomic-write-file`, `encoding_rs` | BSD-3 (the second also MIT or Apache) | Fine |
| `gpui`, and Zed's `sum_tree` (now in gpui's repository, crate `gpui_sum_tree`) | Apache-2.0 | Fine. Heavy, and made for Zed |
| **Zed's `rope`, `text`, `language`, `editor`, `terminal`, `dap`** | **GPL-3.0-or-later** | **Don't copy code from these**, not even one function, unless Strata becomes GPL too. Reading how it works and writing your own is fine |
| Helix (`helix-core`...) | MPL-2.0 | Copy a file and that file stays MPL, with its source open. The rest can be anything. Not on crates.io in a useful form |
| Lapce, floem | Apache-2.0, MIT | Fine. Good place to look at how somebody else did it |

Zed says it itself: "licensed primarily under GPL-3.0-or-later, with Apache-2.0 components where marked" https://github.com/zed-industries/zed . Its server part was AGPL when it was opened in January 2024 https://zed.dev/blog/zed-is-now-open-source ; the readme now doesn't mention
AGPL anymore.

**Strata itself has no licence file and no `license` line.** Then nobody else may legally use, change or share it. Worth deciding before others see it.

## 12. In which order

Every step is useful by itself, and you can stop after any of them.

1. **Resync by itself.** rust-analyzer stays open for the tab you look at. Compare piece by piece, only ask about what changed. No typing yet. The "project changed" button is gone.
2. **Boxes that survive broken code.** The reader that never gives up, for where the boxes are; syn for the rest, only for files that parse. (Other editors already give Strata broken files.)
3. **Typing in one open box or file.** Text, cursor, selection, copy and paste, undo per file, drafts, safe saving, marks for mistakes. Files are the truth, not the map.
4. **Rename, and moving things**, by rust-analyzer. One step in the history, with a list of what will change before it does.
5. **One history** for text, notes and boxes. **The `.strata` file.** Trust.
6. Completion, format on save, run and test. Then look at how it's used, before a terminal or a debugger.

## What Strata should take from this

**Must have**

| | Why | How hard |
|---|---|---|
| A reader that never fails (`ra_ap_syntax`) for the boxes, with syn next to it for what it's good at | Without it a file loses its boxes at every half line. Tried: brackets cost nothing, only open quotes and comments do | Medium. Rewriting *everything* that uses syn would be large; don't |
| Boxes that belong to the text: edits move their start and end, the parser only proposes, nothing disappears while the file is broken | This is what makes typing in a map feel calm. I found nobody who has it ready-made | Medium, and the most new part. Needs trying |
| rust-analyzer stays open while you work, `didChange` instead of a cold start | Gives back most of the 2 to 11 seconds. Costs 1 to 3 GB per open project | Medium |
| A hash per piece, signature and inside apart | Then it's clear what has to be asked again. No salsa needed | Small to medium |
| Saving without losing: a draft first, look if the disk is newer, new file + rename, follow links, keep permissions, line ends and BOM | It's somebody's work. One lost file and nobody trusts it again | Small, but every row of part 5 needs its own test |
| Unsaved text survives a crash | Strata already does it for notes | Small |
| Three texts when the disk changed too: join what's apart, show what isn't | Another editor and git are always there | Medium (`similar` or `imara-diff` for the comparing) |
| Trust, asked once per folder, with a real "only read" | rust-analyzer says itself it assumes trusted code. Zed added this after somebody showed how to run commands just by opening a project https://zed.dev/blog/secure-by-default | Small |
| Selection, visible letters, unfinished text (IME) | Else you can't type properly in half of the world | Medium |

**Great**

| | Why | How hard |
|---|---|---|
| One history in time order; Ctrl Z in a box is for that file, on the map for everything, and it shows where | What the owner asked for, without the surprise. Nobody has it: VS Code has several lists | Medium |
| A rename as one step, that undoes 38 of 40 and *shows* the 2 | VS Code gives up and cuts it in pieces | Medium |
| Undo only in this box (Emacs has it for a selection) | Fits a map perfectly | Small, once steps know their place |
| `.strata`: one thing per line, sorted, `merge=union`, notes shared, places personal unless you say so | In the test: 300 of 300 conflicts the way it's saved now, 0 like this | Small |
| Keys that follow a rename, with `compare.rs` | Notes on code are only worth it if they stay | Medium; most of it exists |
| The last map at once, checked behind it | Opening feels instant | Medium. Say that it's from last time |
| `notify`, with the slow look behind it | Faster, and it says which file. The one-second look works meanwhile | Small |
| Mistakes on the box, run and test one function | Most of what an IDE is used for each day | Small to medium |

**Skip**, at least for now

| | Why |
|---|---|
| A rope, a piece tree, a CRDT | A 20,000-line file takes 7.5 µs per letter in a `String`. Keep it behind a small type, so it can change later |
| tree-sitter | A second opinion about the same code |
| Redoing only a part of the parsing | 20,000 lines take 50 ms from scratch, 1,400 lines a few ms. Do it on another thread, that's enough. If not, the box you're in alone |
| `cosmic-text` or `parley` for the code | Strata's own is nearly there. Borrow `unicode-bidi` and `unicode-segmentation` |
| A terminal | Medium to large, and everybody has one. Clickable output of cargo is most of the use |
| A full debugger | 8 months for Zed's people. Perhaps once: only "stopped here" and the way to it |
| An undo tree with its own keys | Keep the branch, show it on the history page |
| Plugins, remote, working together, other languages | Each one is an editor's worth of work |
| Marks in the user's code to find a box again | Dirt in somebody's file |

## Traps

1. **An open `"` or `/*` eats everything below it.** 54 of 129 names gone with one key. Rule: many boxes below the cursor vanish at once = don't believe it.
2. **The map jumps while you type.** A box that grows pushes its neighbours. Let it settle when you pause, never in the middle of a word.
3. **rust-analyzer is behind you.** Its answer is about a text from a moment ago. Every answer needs the version it was for; move it through the edits since, or throw it away.
4. **Three ways to count a column.** rust-analyzer can do bytes (Strata asks for that: good), LSP's own is UTF-16, people see letters. Bytes in the code, letters only at the cursor.
5. **Editing a piece of a file is still editing a file.** The same function can be open on the map, in a pinned card and as a plain file. One text, many windows onto it. Never a copy.
6. **`rename` over a symbolic link destroys the link**, and the watcher sees your own save as somebody else's.
7. **Half a rename.** Forty files can't be saved as one step. Change the open texts first, all of them; then save; and be able to say how far it got.
8. **Undo that changes something you can't see.** Show it first.
9. **Changing what nobody asked for**: line ends, last empty line, spaces, a format of the whole file. The user sees 400 red lines in git and never comes back.
10. **Commands in a project's settings.** Zed's hole was exactly that. `.strata` has none, ever.
11. **Code that runs at compile time runs when you open it.** `cargo metadata` too: `.cargo/config.toml` can name any program.
12. **The one-line JSON in git.** Every change conflicts with every other change.
13. **`ra_ap_*` changes every week.** Pin one version, in one file of Strata, and only update on purpose. The rust-analyzer *program* and that crate should be about as old as each other.
14. **GPL by copy and paste.** Zed's best parts (`rope`, `text`, `editor`) are GPL.
15. **Everything at once.** xi died of new ideas in every layer, and Lapce shows what one person can carry. New: the map. The rest: dull.

## What isn't sure

- How a box should behave while its text is broken: no source, put together here. The pauses (0.3 to 0.5 s) are guesses, close to Zed's 300 ms for undo.
- The speeds were measured on one fast computer. The parser test is one file of 230 lines and nine kinds of mistakes. The 19,474-line file is one file repeated 14 times.
- If rust-analyzer has a cache on disk by now: not found.
- How much faster a sync gets with rust-analyzer open: not measured, only reasoned.
- How often a note finds its place again with words around it: nobody published a number that I found.
- When Helix and Lapce became good enough for every day: not found. How many people work at Zed: sources don't agree.
- The merge test uses made-up changes. Real people change things closer together.
