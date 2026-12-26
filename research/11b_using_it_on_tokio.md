# Trying to understand tokio's insides with Strata

tokio at commit 5b726c6 (25 December 2026). Done on 25 and 26 December 2026. Everything here was **ran it**, unless it says something else. Pictures are in `tokio_pictures/`, which isn't in the repository, only on the computer this was done on.
The 12 questions were written down before the project was opened (`tokio_pictures/questions.txt`).

## 1. The short version

- 12 questions. Plain searching and reading was better for 7, Strata for 3, and 2 were a draw.
- The strip (`U`, `D`) is wonderful for a chain of calls. Six functions called `park` in a row, each with its line: no search does that.
- But tokio's answers sit where a chain of calls **stops**: at `.await`, at a function kept in a member, at a queue between two threads. Strata stops there too.
- Worse: at one of those places it goes on, wrongly. It says `spawn` leads to polling the task, in 10 steps. tokio's own comment promises it doesn't.
- `Mutex::lock` "sets off 9 functions". The one that waits isn't one of them: "Nothing in the project calls it".
- `TcpStream::connect` isn't on the map at all, and nothing says so. About 160 functions are missing like that.
- rust-analyzer already knows most of it: where `.await` goes, what's switched off and why, what a generic is here. The first two take under a second for all of tokio.
- First to do: tell a call from a name, follow `.await`, look into macros inside `impl`, and fix five sentences that aren't true.

## 2. What we found

### Per question

Steps: one search, key, click or screen of scrolling. For plain reading: one search or one piece of a file.

| # | Question | Strata | Right? | Plain | Better |
|---|---|---|---|---|---|
| 1 | From `tokio::spawn` to the first poll | 13 | up to the queue yes. The way to `poll` is wrong | 9 | plain |
| 2 | Who wakes a task, how does it get back in a queue? | 11 | yes, in two halves you join yourself | 5 | draw |
| 3 | From a `TcpStream` read to epoll and back | 14 | yes, except the two calls into the system | 7 | Strata |
| 4 | What does `Mutex::lock().await` do when it's taken? | 9 | `D` says nothing. The member `queue` says it all | 4 | plain, just |
| 5 | What's unsafe, and what does it rely on? | 6 | a list of 611 places. Not what each relies on | 3 | plain |
| 6 | Which `Schedule` runs here? | 4 | the type says 1, its function says 4. 4 is right | 1 | plain |
| 7 | What do `cfg_rt!` and `pin_project!` make? | 4 | the first yes, by reading it. The second no | 1 for the first. The second needs another tool | plain |
| 8 | What's behind which feature? | 6 | no | 3 | plain |
| 9 | What is Send or Sync by hand, and why? | 4 | the list yes. The reason only when it's a comment | 1 | plain |
| 10 | Which states are in the bits of a task? | 8 | the bits yes, very clearly. One change is filed under "Read by" | 2 | Strata |
| 11 | Where does shutdown happen? | 12 | half. Waiting for the blocking threads is missing | 4 | draw |
| 12 | What breaks if `Semaphore::add_permits` changes? | 6 | 17 of 17 for the code that's on | 1, but 30 lines to sort | Strata |

Two things make this unfair. The plain walk came second, when the answers were known, so its numbers are too low.
And a plain step can be 100 lines of code, which is a lot more work for a person than a click.

### Things that aren't true

These matter most. A missing answer sends you on. A wrong one stops you.

**1. A name counts as a call.** `W` from `spawn` to `Harness::poll`: "The shortest way: 10 steps" (`q01_k_spawn_way_harness_poll.png`). One of the lines is
`poll: poll::<T, S>,` in raw.rs line 61. That only *puts* the function in a table. tokio's comment on `spawn` says: "It is guaranteed that spawn will not
synchronously poll the task being spawned." The strip promises "what's above always calls what's below".
Everything above `raw.rs//poll` is wrong for the same reason, and `U` on `Core::poll` shows *only* this wrong way (`q01_h_raw_poll_fn_up.png`, `q05_e_core_poll_up.png`).
Why: `links.rs` takes the word "function" from rust-analyzer as "this is a call". It means "this is the name of a function".

**2. A dead end where the way goes on.** `RawTask::poll` calls `(vtable.poll)(self.ptr)`. Strata sees no call (`q01_e_rawtask_poll.png`), so `W` from `spawn` to it, or on from it, says "No way".
And `RawTask::schedule`, the step that puts a woken task back in a queue, is drawn as a tiny grey helper (`q02_d_wake_down.png`).
The answer is in Strata: click the *member* `Vtable.poll`. "Made by `vtable`: `poll: poll::<T, S>`. Read by `RawTask::poll`: `(vtable.poll)(self.ptr)`." The strip just doesn't use it.

**3. `.await` isn't followed.** `D` on `Mutex::lock`: 9 functions, and the last one makes a `Waiter` (`q04_b_lock_down.png`). `U` on `Acquire::poll`: "Everything that can lead here: 0 functions. Nothing in the project calls it."

**4. "Nothing changes it once it's made."** Said about `Waiter.waker` (`q04_e_waker.png`). Three functions change it, with `waker.with_mut(...)`. Also said about `Shared.inject`, the queue every thread pushes into.
And under "Read by", not "Changed by": `State.val.fetch_xor(...)`, the moment a task goes from running to done, and `ScheduledIo.readiness.fetch_update(...)`, the moment a socket becomes ready.
Why: `uses.rs` has a list of 17 names that change something from inside. Missing: `fetch_update`, `fetch_xor`, `compare_exchange_weak`, `with_mut`. tokio and tokio-util write those 85 times (ran `rg`).

**5. "Uses up its TcpStream."** Said about `poll_read(self: Pin<&mut Self>, ...)`. It only borrows. The four library folders have about **500** lines like that (ran `rg`, without comments). `holds.rs` treats everything that isn't `&self` or `&mut self` as "self".

**6. "Types that have it: 1."** Said about the trait `Schedule` (`q06_a_schedule_trait.png`). There are 4. Three are written `impl Schedule for Arc<Handle>`, and `Arc` isn't a type on the map. The function `Schedule::schedule` does say 4, but calls three of them `Arc::schedule`.

**7. "unused"** next to `Mutex.resource_span`. It's switched off here (`tokio_unstable`), not unused.

### Things that are missing without a word

- **Functions in a macro inside an `impl`.** `impl TcpStream { cfg_not_wasip1! { pub async fn connect ... } }`. Searching `TcpStream::connect` finds only comments and lines that use it. "Makes one: 4", and `connect` isn't there (`q08_b_stream_file.png` jumps over it).
  A small script counted 170 functions written like that, and 9 of those names are on the map for another reason. Among the missing: `TcpListener::bind`, `UdpSocket::recv_buf`, all of `read_u8` to `write_f64_le`. `files.rs` opens such macros around whole items, and does that well: `spawn` itself is inside `cfg_rt!`. It doesn't inside an `impl`.
- **Code that's off** looks like code that's on. `TcpStream::as_socket` is for Windows. Its page has no word about it (`q08_d_windows_only.png`). Whole files that are off are listed under "Not on the map". Single functions aren't.
- **Which macro was around it.** Nothing on `spawn` says "only with the feature `rt`".
- **Calls into libraries.** `D` on `Driver::turn` never shows `self.poll.poll(...)`, the one line that waits for the system. `D` on `Core::poll` never shows `future.poll(&mut cx)`, the one line that runs *your* code.
- **What happens at the end of a `{ }`.** `Runtime` has a `Drop`, and after it its members go too. `BlockingPool::drop` waits for the blocking threads. Strata: "Everything that can lead here: 0 functions".

- **The best explanation in the project.** `runtime/task/mod.rs` starts with 179 lines about the states of a task and why the unsafe code is safe. That's the answer to question 5.
  Strata shows three words of it: "The task module" (`x9_task_mod.png`). Searching a title from it, "Recursive poll/shutdown": "Nothing with these words" (`x10_search_module_doc.png`).
  tokio's `src` has 3,762 such lines at the top of 89 files. `14_changes_learning_ai.md` found the same from the other side. Here it cost a whole question.

### What the ripgrep run found, checked here

| Found in ripgrep | In tokio |
|---|---|
| calls inside `macro_rules!` aren't links | **yes.** `select!` calls `poll_budget_available` and `thread_rng_n` (select.rs lines 701, 930, 936). Both pages have no "Called by". For `maybe_done`, used by `join!` and `try_join!`, only the use in try_join.rs can count |
| "No way" when a closure is handed over | **yes.** `with_current` runs the closure it gets, and `spawn` gives it `\|handle\| handle.spawn(...)`. `W` between the two: "No way" (`x3_closure_way.png`) |
| a closure looks like a normal call | **yes, and here it's another thread.** `U` on `Context::run`: `Launch::launch`, then `move \|\| run(worker_to_run)` (`x7_run_up.png`). Nothing says that this starts a worker |
| `run(parse())` shows `run` first | same rule, but not visible in the cases tried. In `spawn_inner(AutoBox::box_send(...), ...)` the inner calls are small names on the card, so they have no place in the order (`x5_spawn_order.png`) |
| nothing says when a step is taken | **yes.** `Handle::schedule_task` puts a task in the worker's own queue, *if* this thread is one of the runtime's workers, and in the shared queue otherwise. The strip shows both and no "if" (`x6_conditions.png`). That "if" is the answer to half of question 2 |
| benchmarks and examples count as the program | **yes.** 6 of the first 6 in "It can start at" for `Context::run`, and 147 of its 158 functions, are outside the library (140 in `benches`, counted from the numbers on the map) |

### What worked really well

- **A member as a meeting place.** `ScheduledIo.waiters` puts both halves of question 3 on one page: `poll_readiness` leaves the waker there, `wake` takes it out (`q03_c0_waiters.png`). `Waitlist.queue` does the same for question 4: `push_front` in `poll_acquire`, `pop_back` in `add_permits_locked`. This is the best thing Strata has for async code, and nothing leads you to it.
- **`U` through functions with the same name.** Six times `park` (`q03_h_turn_up.png`).
- **`D` on `raw.rs//schedule`** goes through the trait into both schedulers, with "one of the types that have it" (`q02_f_raw_schedule_down.png`).
- **state.rs from the middle** (`q10_a_state_file.png`): every change of state with its sentence, next to the bits. And the bits from close by (`q10_c_notified.png`).
- **`U` on `Semaphore::release`**: every kind of guard that gives a lock back when it's dropped (`q12_d_release_up.png`). That answers "who wakes me".
- "Takes `&self`, but `State.val` can change without `&mut`." True and useful, on every page.

### What the pictures show

About 50 were looked at at 1600x913, four at 2560x1400, one at 1.25 scale.

| Distance | What works | What doesn't |
|---|---|---|
| Far (`far.png`) | readable, calm | one box has no name at all: `tokio-stream`. In `big1_far.png` it has one |
| | | uses about a third of the width |
| Middle (`m1_runtime_folder.png`) | file names, some types | 78 files in one flat box, and arrows everywhere. `runtime/scheduler/multi_thread` is a folder in a folder in a folder, and you can't see it |
| | | `mod.rs`, `handle.rs`, `park.rs` more than once. About 20 boxes without a name |
| File (`q10_a`, `q08_b`, `m3`) | excellent. The best distance of all | `m3_worker_file.png`: a dozen boxes with only a line |
| Close (`q01_a_spawn.png`) | | you land in 160 lines of comment. The code of `spawn` is below the edge |
| Strip, many callers (`m4_spawn_up.png`) | each line readable | the nearest callers of `spawn` are benchmarks. `JoinSet::spawn` is far up |
| 2560x1400 (`big1` to `big4`) | far and middle get much better. `big4_state.png` holds all of state.rs, readable, in one look | the strip stays 600 wide, with empty map next to it |

More: `m6_sync_hover.png` (the `sync` folder) is the best folder view, with a sentence on some files, but two boxes there have no name. `m7_semaphore_scale125.png` shows that 1.25 scale works well.
`q11_e_runtime_holds.png` answers "what is a `Runtime` made of" at a glance. It lists `blocking_pool`, the member that question 11 was missing.

Search: `spawn` and Enter opens `Spawn` in tokio-test. The function everybody means is the 19th (`search_spawn.png`). `unsafe` and Enter opens `UnsafeCell`.

### Can the missing things be known? Measured

All of this was asked from the rust-analyzer in `bin/` (0.3.3162), with a small script, on this tokio.

| What | Question to rust-analyzer | Answer | Time |
|---|---|---|---|
| where `.await` goes | "definition" on the word `await` | on `self.s.acquire(1).await`: `Acquire::poll`. Of 372 places (some are in attributes): 49 a `poll` of the project, 215 one in a library, 108 nothing, mostly switched-off code | 0.3 s |
| what's off, and why | its hints about a file | 980 pieces, 8,353 of 136,048 lines: "tokio_unstable is disabled" | 0.4 s for 498 files |
| what's unsafe exactly | the mark `unsafe` on each word | not only the block: `new_unchecked`, `*`, `from_raw` | 0.3 s |
| what a generic is here | resting on `task.run()` in worker.rs | "S = Arc<Handle>" | not measured |
| what a macro makes | "expand macro" | `pin_project!` on `Sleep`: 7,381 letters. `cfg_rt!`: the same code with `#[cfg(feature = "rt")]` | not measured |
| where something is dropped | its hints, switched on | 139 places in fs/file.rs | not measured |
| who has a trait | "implementation" on `Schedule` | all 4, and 2 in tests | not measured |

**What following them would change.** A second script built its own graph of `tokio/src`, with the same links. It's rougher than Strata's: it finds functions by how the lines are indented. It gives 277 functions for `spawn`, Strata says 268, so it's close.

| | as it is now | names aren't calls, functions kept in members are followed | and `.await` |
|---|---|---|---|
| `spawn` sets off | 277, polling too (wrong) | 228, no polling (right) | 228 |
| `wake_by_val` sets off | 19 | 113, and it reaches the queue | |
| `Mutex::lock` sets off | 10 | 9 | 85, and `Acquire::poll` is one |

Only 52 names in `tokio/src` are functions that aren't called there. So it's a small group that does much harm.

**Meeting places.** Two functions with no way between them, but one leaves something in a member and the other picks it up. The same script looked for those:

| From / to | Found | Right? |
|---|---|---|
| `TcpStream::poll_read` / `Driver::turn` | `ScheduledIo.waiters`, `Waiters.reader`, `Waiters.writer` | all three, and nothing else |
| `Mutex::lock` / `MutexGuard::drop` | `Semaphore.waiters` | exactly that one |
| `spawn` / `Harness::poll` | `Context.core`, `Core.lifo_slot`, `Core.stats`, `Core.metrics` | two right, two only counters. **It missed the shared queue** |
| `Runtime::drop` / `Core::pre_shutdown` | nothing | missed: it's a "closed" flag behind the shared queue |

## 3. Ideas for Strata

Ordered by how many of the 12 questions each would have helped.

**1. Where two halves meet. Questions 1, 2, 3, 4, 11.**
*"How does this get from here to there, when nobody calls anybody?"* Today `W` says "No way". Instead: "No calls lead there. But they meet at `ScheduledIo.waiters`": two short strips next to each other, with the member in the middle. Left: `poll_readiness` puts a waker in. Right: `wake` takes it out. Click the member for its page.
Data: there already, who changes and who reads each member. The rule: one side changes it, the other uses it, and no function is on both sides. Medium.
Can go wrong: counters meet everywhere. Put members with a number type last, and never show more than 5. It found the right place for 3 of 4 pairs, and said nothing for the fourth. Quite sure it helps: it's *the* question in async code.

**2. A name isn't a call. Questions 1, 2, 5, 6, 11.**
*"Does this run now, or is it only kept?"* `poll: poll::<T, S>` becomes a dashed step: "keeps it in `Vtable.poll`". And `(vtable.poll)(ptr)` goes on to whatever was put in that member. In `W`, a way with a dashed step in it says so on top.
Data: is there a `(` after the name? `syn` knows. The rest is "Made by" of the member. Small for the first half, medium for the second.
Can go wrong: `.map(Sender::new)` isn't followed by a `(` either, and does run. Dashed with "gives it to `map`" is still true. Very sure: it repairs a wrong answer.

**3. Follow `.await`. Questions 1, 3, 4.**
*"What am I waiting for?"* On the line `self.s.acquire(1).await`, the strip goes on to `Acquire::poll` with the word "waits". `U` on `Acquire::poll` shows everybody who waits for it. A small mark on each function that can pause.
Data: one more question to rust-analyzer, on the word `await`. Small. Measured: 0.3 s for all of tokio.
Can go wrong: `async` functions lead to the library's `Future::poll`. Leave those out, the call is a link already. Futures that run together with `select!` aren't found this way. Very sure.

**4. Look into macros inside an `impl`. Questions 3, 8, 11.**
`connect` and about 160 others appear. The macro's name stays on the box: "in `cfg_not_wasip1!`".
Data: the same trick as `unwrapped` in files.rs, for `ImplItem::Macro` and `TraitItem::Macro`. What can't be read as functions goes under "Not on the map". Small. Can go wrong: `write_impl! { ... }` has its own language, so that one is only listed. Very sure.

**5. What's off, and what switches it on. Questions 7, 8, 11.**
*"Is this in my program?"* Off: dim, with "needs `tokio_unstable`". On: one line on the page, "only with the feature `rt`". On the front page a list of features. Click one: everything it brings.
Data: off code with the reason from rust-analyzer, 0.4 s. For code that's on: `#[cfg]` from `syn`, and what the `cfg_...!` macros put in front, one look at each macro. Medium.
Can go wrong: long conditions. Show them as written. Sure.

**6. Doors to the outside. Questions 1, 3, 11.**
*"Where does it touch the system, or my code?"* A thin card at the end of a chain: "`mio`: `Poll::poll`", "`future.poll`: the future you gave to spawn".
Data: rust-analyzer answers with a place in a library, and `links.rs` throws that away. Medium: 4,520 of those in `tokio/src`, so only show them in the strip, and leave out `core` and `alloc`. Fairly sure.

**7. What the generic is here. Questions 1, 6.**
Under a step: "S = Arc<multi_thread::Handle>". In `D`, only that scheduler's branch goes on, the other is folded: "not from here".
Data: rust-analyzer says it when you rest on a call. For the words alone: small. For cutting branches: big, since it must be carried along through five functions. Sure about the words.

**8. What unsafe relies on. Questions 5, 9.**
A page "Unsafe" in "Look closer", next to "Where it can crash": for each place the operation, the `// SAFETY:` line above it, or "no reason written". On a type: "Send, said by hand: when `T: Send`", with its comment.
Data: the mark from rust-analyzer, 0.3 s, and comments. Medium. Can go wrong: tokio writes "Cancel safety" for something else entirely, so searching for the word isn't enough. Fairly sure.

**9. When something is dropped. Questions 4, 11.**
`Runtime::drop`, then "and then its members: `BlockingPool::drop`". On a guard: "gives it back here".
Data: members and their `Drop` are known already: small. Ends of a `{ }` come from rust-analyzer's hints: medium, and 139 in one file is too many, so only for types with a `Drop` of the project. Fairly sure.

**10. The text at the top of a file. Questions 5, 10.**
All of it on the file's page, with its titles, and found by search. Data: `//!` lines, read already and cut after one sentence (`says` in files.rs). Small. Very sure.

**11. A table of bits. Question 10.**
Constants down the side, functions along the top, a mark for sets, clears, looks at. Data: `|= X`, `&= !X`, `& X == X`. Medium. Not so sure: one file in tokio is perfect for it, most projects have none.

**Also confirmed here, described in the ripgrep file:** the condition on each step (questions 2, 4, 10), closures nested under who gets them, with "on another thread" (1, 11), names inside macros as links (7), benchmarks and examples away (1, 12).

**Small repairs:**
- Add `fetch_update`, `fetch_xor`, `fetch_max`, `fetch_min`, `compare_exchange_weak`, `with_mut` to the list in uses.rs. Never say "Nothing changes it" about a Cell, a Mutex, an atomic, or a type that has one inside. Say "Can change from inside".
- `Pin<&mut Self>` is "can change its ...", `Arc<Self>` is "takes a shared one".
- `impl X for Arc<Y>` counts for `Y`, and is called `Arc<Y>`.
- Off members: "off here", not "unused".
- Never draw a step as a small grey name when it calls through a member.
- Land on the code, not on 160 lines of comment. Fold comments over 10 lines.
- Search: a `pub` function of the biggest package before one in a test helper.
- Folders in a folder: draw `runtime/task`, `runtime/scheduler` as groups when there are more than about 25 files.

### Kind by kind: what should be on the map, and can it be known?

| | What should be there | Can it be known from the code? |
|---|---|---|
| async | where `.await` goes on; which functions can pause; who leaves a waker where, and who takes it | the first two exactly. The third: which members, yes. Which one of a thousand sockets, no |
| traits, `dyn` | all types that have it, `Arc<...>` too; which one runs here | the list yes. Which one: only when the generic is fixed near the call. For `dyn`, a list of who it could be. tokio's `src` hardly uses it apart from errors and closures. Its own `dyn` is the table in raw.rs |
| tables of functions | who's put in, who calls it | yes in the project. `RawWakerVTable` goes into the standard library and comes back out of `wake()`. That needs a note, or a built-in rule for this one type |
| macros | code inside them, on the map; the macro's name on the box; what a `macro_rules!` calls; "what does it make" on a click | yes, rust-analyzer writes it out |
| unsafe | the exact operation and the written reason | the operation yes. If the reason is *true*, no |
| features | on or off, what for, what else comes with it | yes for this computer. Every combination at once: no |
| generics | `S = Arc<Handle>` on the step | yes at one call. Along a whole chain it's real work |

### You are not reading this like the one who tested it

No person tested this. It was a program that reads a page of text at once, never gets lost by flying, and knew tokio's insides before. So it could go straight to
`ScheduledIo.waiters`. A person wouldn't know that name, and that's exactly why idea 1 is on top. The steps favour whoever knows where to look.
Nothing here says how fast or pleasant anything is for a person.

## 4. Not worth it, and why

- **Showing what `pin_project!` makes, on the map.** 7,381 letters for one struct, and no question needed them. A click that opens it is enough.
- **Every drop.** 139 in one file.
- **All states and changes between them drawn as a picture.** The conditions sit in closures (`if curr.is_cancelled() { return ... }`). Half a picture would be worse than the good page there is now.
- **"268 functions" and "Tests that reach it: 620".** Never helped with any question here.
- **A special mode for `loom`.** It's 9 files, and it's switched off. Idea 5 covers it.

## 5. What we couldn't confirm

- The number of plain steps for questions 1 to 5, 7 and 8 without knowing the answers first.
- If a note (`A::b -> C::d = why`), which Strata offers next to "No way", repairs questions 1 and 2. It wasn't tried. It would be needed seven times for raw.rs alone.
- If the meeting places work in other projects. Four pairs, one project, and a rough script instead of Strata's own graph.
- The 170 functions in macros come from a script that looks at indentation. The true number can be a few off.
- How long rust-analyzer takes to say what generics are for a whole project.
- If a person finds `U` with 389 functions as useful as it looks.
