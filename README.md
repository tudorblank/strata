# Strata

Turns a Rust codebase into a map you can zoom into, in your browser.
From far away you see folders and who uses whom. Closer: files, and which of them use each other. Then functions: what
each one takes, what it's for and what it calls. Closest: the code itself, where every name that belongs to the project
can be clicked. Code only appears once you can really read it. Before that you see its shape.

Every type has two parts: what it's made of (members, green) and what it can do (functions, blue).
The number next to a member is how often it's used. A full dot: something changes it. A ring: it stays the way it was
made. Click it to see who changes it, who makes it and who reads it, line by line.

An orange dot next to a function: it can change its type (`&mut self`). `&mut` is orange in every signature too.
A type shows who holds one and who only borrows it, which traits it has, and its functions in groups: makes one, can
change it, only looks at it. A folder shows what the others can use from it.

An arrow that leaves the screen has the name of where it goes. Click the name to go there.

    cd strata
    cargo run -- ../komal_rust

It opens http://127.0.0.1:7171 and follows every save. Ctrl+C stops it.
Only this computer can open the page, and Strata never changes the project it reads.

    --print    only prints the folders and the arrows between them
    --no-open  doesn't open the browser
    --editor   what opens a line of code, like "code -g {file}:{line}". Without it, Strata looks for one you have

It needs rust-analyzer: either installed, or as `bin/rust-analyzer`. It stays open, so a save is on the map in about
half a second. That takes memory, as much as your editor's own: 2.8 GB for Komal.

## What you can ask

    U  what leads here          everything that can end up at this function, or change this member
    D  what it sets off         everything that can happen after it, in order, and what that can change
                                on a type: what's inside it all the way down, and who has one
    W  a way to something       from this function to another one, a type or a member, line by line
    P  keep it open             next to the map, while you go on
    E  open in your editor
    /  search                   names first, then the code itself
    Backspace, Shift Backspace  back and forward

U, D and W open a strip next to the map: one card per step, with the line of code that leads to the next one. What's
above always calls (or holds) what's below. Rest on a card to see its way on the map, click it to go there. The up and
down arrow keys go from card to card. Small helpers are only names inside a card.

Click an arrow to see the lines behind it. The front page has where you were last time, where it can crash, the tours, what changed, what's gone, what your change
can affect, what nothing uses, and which folders use each other.

What it can't know: what a library calls back (write that in the notes), and `a[i]` on your own types.
"Where it can crash" only knows what's written: unwrap, expect, panic!, assert! and `a[i]`. Not what a library does.
"Held by" is about types, not about one value while it runs.
"What leads here" is what can happen, not what always does.

## What does what

    src/files.rs          finds the project's files
    src/outline.rs        finds where every function, type and member starts and ends
    src/rust_analyzer.rs  keeps rust-analyzer open and talks to it
    src/links.rs          asks it what every name points to
    src/uses.rs           is a member read, changed or made there?
    src/holds.rs          does a member own what it has, share it or borrow it?
    src/fails.rs          where can a function crash or give up?
    src/changes.rs        asks git what's new, what's gone, and which commits wrote it
    src/notes.rs          reads what's in notes/, written by hand
    src/map.rs            puts all of that together
    src/server.rs         shows the page, watches for saves, opens your editor

    web/graph.js    who can lead to what
    web/layout.js   decides where everything goes, and remembers it
    web/view.js     draws it: camera, boxes, arrows
    web/code.js     colors the code
    web/panel.js    the right side, and the small window with code
    web/steps.js    the strip next to the map
    web/pins.js     the functions you keep open
    web/tour.js     the tours
    web/main.js     mouse, keys, search, what's lit, and going places

    research/       what other tools do, how people read code, and how Strata compares

## Notes

The code can't say what a folder is for. That goes in `notes/<project>.txt`, one line each:

    gpu = Puts the pixels on screen
    gpu/composer.rs = ...
    Composer::compose = ...
    CanvasPanel::draw -> CanvasCallback::paint = egui calls it, so the code doesn't show it
    never utils -> * = Plain values know nothing about the rest
    tour: From tiles to your screen
    > CanvasRenderer::update = what to know when you're here
    > Pyramid::update = and here

Strata says so when a note is about something that's gone, or when a file has none. A broken rule turns red.
