# Strata

Turns any Rust project into a map you can zoom into, in your browser. For when code grew faster than your understanding
of it.

- **Far away:** folders, and who uses whom.
- **Closer:** files, types and functions. What each one takes, what it's for and what it calls.
- **Closest:** the code itself. Click any colored name to go to it.

The links come from rust-analyzer, so they're looked up and not guessed. Every save is on the map a moment later.

## Start it

    cd strata
    cargo run -- /path/to/a/project

It opens http://127.0.0.1:7171. Ctrl+C stops it. Without a path it takes the folder you're in.

You need `cargo`, and rust-analyzer: either installed, or as `bin/rust-analyzer` in this folder. With git you also see
what changed.

Any folder with a Cargo.toml works, and any folder inside one. One package of a bigger project works too. If it uses a
package next door, the front page says which folder to open to see both.

    --no-open  doesn't open the browser
    --print    only prints the folders and the arrows between them
    --careful  doesn't run the project's build.rs and macros. What they write isn't on the map then
    --editor   what opens a line of code, like "code -g {file}:{line}". Without it, Strata looks for one you have

Only your computer can open the page. Strata never changes your code.

**Reading a project runs parts of it:** its build.rs and its macros, like `cargo build` or opening it in an editor does.
`--careful` leaves those out, but it isn't a cage: a project's cargo settings can still start programs. Don't open code
you really don't trust.

## How long it takes

| Project | Functions, types and so on | Until you see the map |
|---|---|---|
| mini-redis, fd, anyhow | under 500 each | 4 to 6 s |
| ripgrep | 4,300 | 9 s |
| serde | 2,200 | 10 s |
| tokio | 9,900 | 24 to 29 s |
| all of bevy | 40,000 | 6 minutes, and 12 GB of memory |

The first time can take longer, because the project's libraries have to be read too. After that rust-analyzer stays open,
so a save takes about a second. It needs as much memory as it does in your editor, often 2 to 3 GB. For something as big
as bevy, open one part: `cargo run -- ../bevy/crates/bevy_ecs`.

## What you see

**Types** have two parts: what they're made of (members, green) and what they can do (functions, blue). A type shows who
holds one, who only borrows it, which traits it has, and its functions in groups: makes one, can change it, only looks at
it. Functions it gets in other files, or under another name, are listed too.

**Members** have a number: how often they're used. A full dot means something changes it, a ring means it stays the way it
was made. Click one to see who changes it, who makes it and who reads it, line by line.

**Functions** have an orange dot if they can change their type (`&mut self`).

**Arrows** go from who uses something to what it uses. Click one to see the lines behind it. One that leaves the screen has
the name of where it goes, and you can click that. With many folders only the strongest arrows stand out: point at a folder
to see its own.

**Boxes** fit what's in them. A small folder is drawn bigger so you can read its name, and its code grows along.
Everything keeps its place when you save, unless you add or remove a folder. "Tidy up the map" on the front page starts over.

**The front page** has where you were last time, what changed since the last commit and what that can affect, what's gone,
where it can crash, what nothing uses, what only tests use, which folders use each other, your tours and broken rules, and
what isn't on the map with the reason.

## What you can ask

    U  what leads here          everything that can end up at this function, or change this member
    D  what it sets off         everything that can happen after it, in order, and what that can change
                                on a type: what's inside it all the way down, and who has one
    W  a way to something       from this function to another one, a type or a member, line by line
    P  keep it open             next to the map, while you go on
    E  open in your editor
    /  search                   names first, then the code itself
    F  the whole map
    T  show the tests too
    Esc                         let go
    Backspace, Shift Backspace  back and forward

U, D and W open a strip next to the map: one card per step, with the line of code that leads to the next one. What's
above always calls (or holds) what's below. Rest on a card to see its way on the map, click it to go there. The up and
down arrow keys go from card to card. Small helpers are only names inside a card.

## What it can't know

- What a library calls back. Write that in your notes.
- `a[i]` on your own types.
- "Where it can crash" only knows what's written: unwrap, expect, panic!, assert! and `a[i]`. Not what a library does.
- "Held by" is about types, not about one value while it runs.
- "What leads here" is what can happen, not what always does.
- Code that's switched off here, for another system or an extra feature. The front page lists those files.

## Your notes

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
your projects, not about Strata. So keep a copy yourself.

## What does what

    src/files.rs          finds the project's packages and files, and what they say about themselves
    src/outline.rs        finds where every function, type and member starts and ends
    src/rust_analyzer.rs  keeps rust-analyzer open and talks to it
    src/links.rs          asks it what every name points to, and which files are switched off
    src/uses.rs           is a member read, changed or made there?
    src/holds.rs          does a member own what it has, share it or borrow it?
    src/fails.rs          where can a function crash or give up?
    src/changes.rs        asks git what's new, what's gone, and which commits wrote it
    src/notes.rs          reads your notes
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
