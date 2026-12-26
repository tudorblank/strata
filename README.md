# Strata

Turns any Rust project into a map you can zoom into. For when code grew faster than your understanding of it.

A native program, written in Rust and drawn by your graphics card. wgpu takes what the system has: Vulkan,
Direct3D, Metal or OpenGL.

- **Far away:** folders, and who uses whom.
- **Closer:** files, types and functions. What each one takes, what it's for and what it calls.
- **Closest:** the code itself. Click any colored name to go to it.

Click a box to select it: you see what it's connected to, and the map stays where it is. Click it again to go there.

The links come from rust-analyzer, so they're looked up and not guessed.

## Start it

    cd strata
    cargo run --release

Then open a folder with a Rust project in it. If Strata can't read it, it says why. The program itself is
`target/release/strata`, and works from anywhere. You can also give it one or more folders right away:
`strata ../shop ../bakery`.

**Every project has its own tab.** `Ctrl T` opens another one, and the start page has the last eight.

**Strata keeps up by itself.** Save a file in any editor, or let git go to another version, and the map follows. What you look
at stays where it is. Is something half typed, so it can't be read? Then that one piece stays as it was, with a red edge, and
the rest is new already. A project in another tab catches up when you go there. F5 reads all of it again from the beginning.

**It also says what's wrong.** The compiler looks at the code each time you save, and what it says is on the map. See
[What's wrong](#whats-wrong).

You need `cargo`, and rust-analyzer: either installed, or as `bin/rust-analyzer` in this folder. With git you also see
what changed.

Any folder with a Cargo.toml works, and any folder inside one. One package of a bigger project works too. If it uses a
package next door, the Project page says which folder to open to see both.

    --print    only prints the folders and the arrows between them. Without a path it takes the folder you're in
    --careful  doesn't run the project's build.rs and macros. What they write isn't on the map then
    --editor   what opens a line of code, like "code -g {file}:{line}". Without it, Strata looks for one you have

Nothing leaves your computer, and Strata never changes your code.

**Reading a project runs parts of it:** its build.rs and its macros, like `cargo build` or opening it in an editor does.
`--careful` leaves those out, and the compiler with them, but it isn't a cage: a project's cargo settings can still start programs. Don't open code
you really don't trust.

## How long it takes

| Project | Functions, types and so on | Until you see the map |
|---|---|---|
| mini-redis | under 500 | 2 to 3 s |
| ripgrep | 4,300 | 5 to 6 s |
| tokio | 10,000 | 11 s |
| all of bevy | 40,000 | 6 minutes and 12 GB of memory, with an older and slower Strata |

The first time takes longer, because the project's libraries have to be read too: tokio took 19 s. After that, a file you save
is on the map in 0.3 s (mini-redis), 0.5 s (ripgrep) or 1 s (tokio). Did you change something others can use, like a function's
name? Then Strata also checks every other file again, in the background. Until that's done it says "Catching up…".
What the compiler says comes a moment later: 0.4 s after you save in mini-redis. The first time it takes as long as a first `cargo check`.
Another Cargo.toml, build.rs or macro package means starting again, and that takes as long as opening it.

rust-analyzer stays open for that, and needs as much memory as it does in your editor: often 1 to 3 GB for each project. In a
tab you haven't looked at for five minutes it's closed. The map itself needs 0.1 GB for mini-redis and 1 GB for tokio. For
something as big as bevy, open one part: `bevy/crates/bevy_ecs`.

## What you see

**Types** have two parts: what they're made of (members, green) and what they can do (functions, blue). A type shows who
holds one, who only borrows it, which traits it has, and its functions in groups: makes one, can change it, only looks at
it. Functions it gets in other files, or under another name, are listed too.

**Members** have a number: how often they're used. A full dot means something changes it, a ring means it stays the way it
was made. Click one to see who changes it, who makes it and who reads it, line by line.

**Functions** have an orange dot if they can change their type (`&mut self`).

**Arrows** go from who uses something to what it uses. Click one to see the lines behind it. One that leaves the screen has
the name of where it goes, and you can click that. With many folders only the strongest arrows stand out: point at a folder
to see its own. The arrows between folders stay when you zoom in: lines at first, dots once the files are open, and gone when
you're reading functions.

An arrow never runs over what you're looking at: it goes behind folders, files and code. And not every arrow is as clear as the next.
What's used most comes first, then the short ones. About ten of those are clear, and the rest is faint. That's about the arrows you can see now, so zoom in
and others come forward. One that only passes by, between two things that aren't on your screen, you hardly see. Point at a
file or a folder for all of its own arrows.

**Boxes** fit what's in them. A small folder is drawn bigger so you can read its name, and its code grows along.
Everything keeps its place when the code changes, unless you add or remove a folder. "Tidy up the map" on the Project page starts over.

**Outlines** help you see where one box stops. The one below the mouse has the brightest, then the boxes around it, then the ones
next to it.

**Gray** is code that's switched off here, with the reason next to it: "only on Windows", "only with the feature “pcre2”". The Project
page has all of it, sorted by reason.

**What the project says about itself** is at the top of a folder or a file: the whole text, with its titles. `/` finds words in it too.

**The side bar** has pages: what you selected, Project, Problems, Changes, Notes and Help. On a page everything is in sections you can open
and close, and Strata remembers which ones you like open. What you need least often starts closed.

**"Start here"** on the Project page has the beginning of the README, where the programs start, the examples, what a library gives to
other projects, the longest introductions, and the types that are inside many others. Those are places to begin. Strata
can't know what's important.

**The Project page** also has where you were last time, where it can crash, what nothing uses, what only tests use, which folders use each other, your tours and broken rules, and
what isn't on the map with the reason.

## Make it yours

**Sticky notes.** `N` puts one where the mouse is, or click "Note". Type what you want, and click next to it when you're done. It sticks to
the box below it and goes where that box goes. Drag it to another place, or give it another color. From far away it's a small
square.

Drag any side or corner of a note to give it another size. A note remembers at which zoom that was: there its text has the normal
size, and from there it gets smaller and bigger with the map (never bigger than 125%, or it would cover the code). Can't read it
at this zoom? Give it another size here, and this is its zoom from now on. That also works with the small square: drag its corner.

`/` finds what's in your notes, and the Notes page lists them all. Is the code of a note gone? Then the note goes to the file it was in, and
says so.

**Move boxes** at any zoom: a function, a type, a file or a whole folder. Hold Shift and drag, or press `M` and just drag. The others
make room, and the box around it grows if it has to. `Ctrl Z` undoes it. "Put its boxes back in Strata's order" does that for one
box, "Tidy up the map" for all of them. When the code changes, what you moved stays where you put it.

- A box can't leave the box it's in: a function belongs to its file, wherever you put it.
- Boxes never lie on top of each other.
- With the tests shown it's another map. Boxes you move there don't move in the one without them.

**Your Strata project** is all of that: your notes and the boxes you moved. Every Rust project you open has one, in a tab you can
close. Change something and there's a dot on its tab and a Save button: it waits for you to save it (`Ctrl S`). Undo it all and there's
nothing to save. Close it before that, and Strata asks: save, don't save, or cancel. "Don't save" goes back to how you last saved it.

Did Strata or your computer stop before you saved? Then your work is still there when you open the project again, and still waiting to be saved.
Where you were, what you kept open, what you've read and which sections you like open save themselves.

The Notes page says in which file it is. That's in Strata's own `memory/`, never in your project, so copy it if you want to keep it
safe. It only fits a project at the same path. Don't open the same project in two Stratas at once: the last one that saves wins.

## What's wrong

Strata runs `cargo check` when you open a project and each time you save, and puts what it says on the map.

- **Far away:** a red number on every closed box with errors in it. Only warnings? Then it's an orange ring. Click it to see them.
- **Closer:** a red edge around the function, a wave below the code, and behind that line what's wrong. Rest on it for all of it.
- **Click a problem, or press F8:** every place it's about lights up, with the compiler's own words next to it. A place that isn't on your
  screen has a sign at the edge with its line of code, so you don't have to go and look. Click the sign to go there anyway.

**When it's about borrowing,** you see it beside the code: ○ is where it's borrowed, ● is where it's still needed, and ✕ is what can't happen in
between. A borrow ends where it's used the last time, not at a `}`. When the compiler uses words Strata doesn't know, there's no drawing, only its words.

The Problems page has all of them. A problem has what the compiler suggests, exactly what it would say in a terminal, and its long page about that error.

A mark is only on a line that's still exactly the same as when the compiler looked. You changed it? Then the mark is gone until the
compiler has looked again, and the list says "changed since".

It works in a folder of its own, with half of your processor, and stops when you save again. So your own `cargo build` never has to wait for it, but it
does need disk space: 0.1 GB for mini-redis, 0.6 GB for tokio. It never goes online: is a library not on your computer yet, then it says so.

## What changed

The Changes page has this. Yellow is what changed. You choose since when: the last commit, `main` (where your branch left it), any commit, branch or tag, or
**your last look**: the moment you said "I've seen it all". That one works without git too.

Strata says what kind of change it is: new, takes or gives something else now, only the inside is different, only moved or
renamed, only comments or layout. The last two don't glow and don't have to be read. It adds what you'd want to know, like "can
crash now" or "was `next_int`". Which folder uses another one now is there too, and what's gone.

**C reads your change** in a strip: who uses something comes first, then what it uses, and never the alphabet. What has nothing to
do with each other is in parts of its own. Each card has the old and the new lines, and who uses it but didn't change.

**The circle** next to a change is for you. Space or R fills it: you understand this code. Change the code and it's open again.
Other layout or comments don't open it.

## What you can ask

    U  what leads here          everything that can end up at this function, or change this member
    D  what it sets off         everything that can happen after it, in order, and what that can change
                                on a type: what's inside it all the way down, and who has one
    W  a way to something       from this function to another one, a type or a member, line by line
    C  read your change         one piece after the other. Space: read, on to the next
    R  I've read this           or not after all
    P  keep it open             next to the map, while you go on
    E  open in your editor
    /  search                   names first, then the code itself
    F  the whole map
    T  show the tests too       and benchmarks, build.rs, and the examples of a project that has a program
    N                           a sticky note, at the mouse
    M, or Shift and drag        move boxes
    Ctrl Z, Ctrl Shift Z        undo a move or a note, or not after all
    Ctrl S                      save your notes and the boxes you moved
    Esc                         let go
    Backspace, Shift Backspace  back and forward
    Ctrl +, Ctrl -, Ctrl 0      everything bigger, smaller, or as it was
    F11                         the whole screen
    F5                          read all of it again
    F8, Shift F8                the next problem, or the one before
    Ctrl O, Ctrl T              open a folder, or the start page
    Ctrl Tab, Ctrl 1 to 9       another tab
    Ctrl W                      close this one

On a Mac, ⌘ does what Ctrl does.

U, D and W open a strip next to the map: one card per step, with the line of code that leads to the next one. What's
above always calls (or holds) what's below. Rest on a card to see its way on the map, click it to go there. The up and
down arrow keys go from card to card. Small helpers are only names inside a card.

Above that line is what it needs: `if haystack.is_stdin()`, `for each path in paths`, or `unless args.is_empty()` when
there's a `return` for that higher up. Is it in a closure? Then you see who gets that closure, and who runs it: a line of
the project, "in another task", "right there, once or not at all". An `async fn` nobody waits for says who does later.
"Waits" is an `.await` and "can fail" is a `?`. Does it happen in several places, or need a lot? Click "also in 2 other
places" or "3 more" to see all of it.

With W there's also what can stop it before that: every `?`, crash and `a[i]` on the way. Click a condition to say "not this
way", and Strata looks for another. Back undoes it. When calls alone don't lead there, W goes through closures and functions
that are handed over too. Those steps are dashed.

## What it can't know

- What a library calls back. Write that in your notes.
- Every closure. Strata follows one through variables, arguments, members and results. It loses it in a tuple, a raw pointer,
  a macro of the project, or a library, and then it says so. It knows what the everyday functions of the standard library and
  tokio do with one, not those of other libraries.
- Which closure it is this time. If one line can run 7 different ones, it says "one of 7".
- U and D only follow calls. Closures and functions that are handed over are listed next to them.
- What an `.await` runs, if that's in a library or inside `select!` and `join!`. An `async fn` of yours is a call, so that one is there.
- What a step needs is what's written around it. A function that's called before it can still crash inside, or never come back.
- What a macro of the project uses. "What nothing uses" leaves out every name such a macro writes, and says how many.
- `a[i]` on your own types.
- If you really understand what you've read. A filled circle only says that you said so.
- That a function with another name *and* other code is the same one. It says "looks like it was" with a percentage, and lists the
  old one under "gone" too. Small ones are just new and gone.
- If an arrow between folders is new, when Strata wasn't open at that old commit. Then it only lists the arrows that are all in new lines.
- What changed outside functions, types and constants, like a `use` line, or in Cargo.toml.
- All mistakes at once. The compiler gives up on a package with mistakes, and on everything that uses it. Solve those, and there can be more.
- What's wrong in code that's switched off here, or before you save.
- That `use a::{b, c}` inside a function is the same in another order. That counts as a change.
- "Where it can crash" only knows what's written: unwrap, expect, panic!, assert! and `a[i]`. Not what a library does.
- "Held by" is about types, not about one value while it runs.
- "What leads here" is what can happen, not what always does.
- Who uses code that's switched off here, and what it uses. A whole file that's switched off isn't on the map. The Project page
  lists it, with the reason.
- What a macro inside an `impl` writes, if it isn't normal code. The macro is on the map then, not its functions.

## Notes in a file

Sticky notes are the easy ones. These can do more: draw arrows, set rules and make tours.

What a folder, a file or a function is for comes from its own comments (`//!` and `///`) and from Cargo.toml. What the
code can't say goes in `notes/<the project's folder name>.txt`, one line each. Your notes win over the comments.

    shop = Everything about buying
    shop/cart.rs = What you want, before you pay
    Cart::add = Two of the same become one line
    Page::show -> Button::clicked = The library calls it, so the code doesn't show it
    never utils -> * = Plain values know nothing about the rest
    tour: From the cart to your door
    > Cart::pay = What to know when you're here
    > Order::send = And here

- `->` draws an arrow the code doesn't show.
- `never` is a rule. A broken one turns red.
- `tour:` is a walk through the code, one stop per line.

Strata says so when a note is about something that's gone, or when a file has none. Git ignores `notes/`: they're about
your projects, not about Strata. So keep a copy yourself. `memory/` is ignored too. It has your sticky notes, the boxes you moved, where you
were the last time, which projects you opened, what you've read, and a copy of the project's Rust files from your last look. Strata makes the first copy when it
opens a project.

Is the folder Strata was built in gone, or on another computer? Then `notes/`, `memory/` and `bin/` are looked for in
`~/.local/share/strata`, `%APPDATA%\strata` or `~/Library/Application Support/strata`.

## What does what

Reading a project:

    src/files.rs          finds the project's packages and files, and what they say about themselves
    src/shelf.rs          has the last good text of each file, also when you're in the middle of typing
    src/facts.rs          all that one text says by itself, worked out once
    src/outline.rs        finds where every function, type and member starts and ends
    src/rust_analyzer.rs  starts rust-analyzer and talks to it
    src/links.rs          asks it what every name points to, again only where that can be different, and what's switched off, and why
    src/intro.rs          what a project says about itself: titles, text, lists and examples
    src/calls.rs          is a function called there or only named, and what runs first?
    src/when.rs           what has to be true before a piece of code runs?
    src/given.rs          where does a closure run, and who waits for a future?
    src/uses.rs           is a member read, changed or made there?
    src/holds.rs          does a member own what it has, share it or borrow it?
    src/fails.rs          where can a function crash or give up?
    src/compiler.rs       runs the compiler, and stops it when you save again
    src/problems.rs       what it says, and where that is on the map
    src/changes.rs        asks git which files are different, and which commits wrote a piece of code
    src/compare.rs        which piece was which before, and what kind of change is it?
    src/looked.rs         remembers how the project was when you last looked
    src/notes.rs          reads your notes
    src/data.rs           the map: everything we know about a project
    src/map.rs            puts it together
    src/reader.rs         reads a project, notices when it changes, and opens your editor
    src/places.rs         files and folders on Linux, Windows and macOS

Showing it:

    src/world.rs, graph.rs   who can lead to what
    src/layout.rs            decides where everything goes, and remembers it
    src/view.rs              draws the map: camera, boxes, arrows
    src/marks.rs             draws what the compiler says
    src/code.rs              colors the code
    src/ask.rs, strip.rs     the questions, and the strip next to the map
    src/order.rs             in which order you read a change
    src/panel.rs, doc.rs     the right side
    src/sticky.rs            sticky notes, and typing in general
    src/small.rs             search, tours, what you keep open, and the small window with code
    src/app.rs               one project: what a click or a key does
    src/desk.rs              the tabs and the start page
    src/window.rs, ui.rs     the window, the mouse, the keys and the buttons
    src/gpu.rs, paint.rs, fonts.rs, shapes.wgsl   shapes and letters, and how they get on the screen

    src/check.rs    the whole program without a window, for tests: `cargo run --features check -- PROJECT --check`

    research/       what other tools do, how people read code, and how Strata compares
