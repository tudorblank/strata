# Changes, learning a codebase, and AI helpers

Looked up and measured on 25 December 2026. Three groups: (A) understanding a change and time, (B) learning a codebase, (C) Strata next to AI helpers.

How to read it: **[ran]** = we ran it and give the number. **[code]** = read in the source. **[maker]** = the maker says so. **[user]** = someone who uses it. **[study]** = a study, with how many people. "Piece" = one function, type or constant, as on the map.

---

## 1. The short version

1. **Best new find: "these two usually change together, and no arrow says so."** In tokio, `join!` and `try_join!`, or the two ways to build a runtime. Its hints were right 52 % of the time. "Everything one arrow away" was right 10 %. [ran] In ripgrep it was weaker (40 %) and spoke up for only 8 % of the changes.
2. **Strata's list of changes says too little, and is sometimes wrong.** It misses some deleted functions, shows a rename as "gone", and can't tell new layout from new code. [ran]
3. **"Compare with main" is cheap.** Git needs 0.004 to 0.07 s. Only the starting point has to change.
4. **The order you read a change in matters a little.** People ask for it (66 % of 1,355), but no test shows clearly that it finds more bugs.
5. **PageRank as "read this first" doesn't work well.** 1 of ripgrep's 13 important types in its top 10. What does work is already written: the project's own introductions. Strata shows one sentence of them and drops the rest.
6. **A hand-written tour beats one made by AI**: 83 % against 57 % on a quiz, but with 5 learners, and by the makers of the tool.
7. **Exact links for an AI helper:** they save reading and give fewer wrong places. They don't clearly solve more tasks. Rust may gain more than most, but nobody measured that.
8. **Don't build:** scores, bug forecasts, "who knows this", explanations by AI, quizzes.

---

## 2. What we found

### A. Understanding a change and time

#### What others do

| Tool | What it does | What's good | What's not |
|---|---|---|---|
| [CodeScape](https://github.com/bytewise-solutions/codescape/blob/master/docs/user-guide.md) | Compares any two commits, tags or branches on the map, all at once or commit by commit. Sorts by risk: "used by 12", "signature", "untested", "new upward dependency". You tick what you've read | The tick remembers the text. If the code changes again it says "changed since review". It copies old versions to its own folder and leaves your project alone [maker] | "Renamed or moved blocks show as removed plus new" [maker] |
| [difftastic](https://github.com/Wilfred/difftastic) | Compares the structure and not the lines | A line that's only split in two isn't a change [maker] | It doesn't find moved code, says a [competitor](https://semanticdiff.com/blog/semanticdiff-vs-difftastic) |
| [SemanticDiff](https://semanticdiff.com/blog/semanticdiff-0.8.8) | The same, with moves and renames. Rust since December 2023 | [maker] | It warns that new Rust syntax can be missing [maker] |
| [sem](https://github.com/Ataraxy-Labs/sem) and weave | Changes per function: added, changed, moved, renamed, only looks. Also "callers this change leaves behind" | Closest to what Strata needs, and written in Rust [maker] | tree-sitter, so callers are found by its own rules |
| GumTree and family | Match old and new syntax trees | The base of most research | Wrong matches in 20 to 29 % of file versions ([study](https://arxiv.org/abs/2103.00141), ten Java projects) |
| [Devin Review](https://docs.devin.ai/work-with-devin/devin-review) | An AI groups the parts of a pull request, orders them, explains each. Shows a move as a move | The grouping | The explanations "may contain mistakes" [maker]. Private code goes to their servers |
| GitHub | New "Files changed" page [for all since January](https://github.blog/changelog/2026-01-22-improved-pull-request-files-changed-page-on-by-default/), [stacked pull requests](https://github.blog/changelog/2026-10-06-stacked-pull-requests-generally-available) for all since October | Small steps, each reviewed alone | We found nothing about the order of files |
| Graphite | Stacked pull requests. [Bought by Cursor](https://graphite.com/blog/graphite-joins-cursor), December 2025 | Makes changes smaller instead of showing big ones better | About teams, not about reading |

**What that means.** Small changes are the best-proven help: reviews of small changes find clearly more ([Baum and others](https://zenodo.org/records/2001923/files/article.pdf), 50 people). A map can't make a change smaller. It can split it into parts that have nothing to do with each other.

#### Does the reading order matter?

File 05 of round one says nothing was found about this. There is something:

- Files shown later get fewer comments. Seen at [IntelliJ](https://arxiv.org/abs/2306.06956) and in an earlier study [abstract only].
- 330,343 pull requests: files at place 1 had a later bug in 56.7 % of cases, at place 30 in 61.5 %. "Modest", say the [authors](https://arxiv.org/abs/2609.22610). It's a link, not a cause.
- [1,355 developers](https://arxiv.org/abs/2609.04207): 10.2 % find alphabetical order best. 66 % want to choose, by what depends on what.
- [23,241 pull requests](https://arxiv.org/abs/2506.10654): in 44.6 % people commented in another order. No single order won.
- The one real test we read (Baum, 50 people): a tendency that a better order is faster, "but cannot conclude this reliably".

So: worth doing, because people want it and the usual order is a coin flip (next part). Don't promise fewer bugs.

#### How people review what an AI wrote

- 33,596 pull requests by AI helpers in popular projects: [61 % got no review at all](https://arxiv.org/abs/2605.02273). Of those that did, 59 % were only reviewed by other AI.
- People who let AI write code for a library they didn't know scored about 15 points lower on a quiz after it ([52 people](https://arxiv.org/abs/2601.20245), by an AI maker). Those who asked it questions to understand did well.
- Users ask for a "review plan": parts in a good order, dull parts hidden ([user](https://news.ycombinator.com/item?id=46934303), February 2026).

The question behind it: *"What did it do, did I see all of it, and what did it touch that I didn't expect?"*

#### What can be computed from git [ran]

We wrote a small program. It reads every commit, cuts old and new files into pieces with `syn`, and compares them.

| | ripgrep | tokio |
|---|---|---|
| Commits that touch Rust code | 1,167 | 3,924 |
| Time for the whole history, one processor core | 12.7 s | 26.3 s |
| Time for the last 1,000 of them | 11.4 s | 8.1 s |
| Files it couldn't read | 45 | 157 |
| `git diff` with 10, 100, 1,000 commits ago | not measured | 0.004, 0.02, 0.07 s |
| History of one function (`git log -L`) | 0.02 s | 0.07 s |

**What kind of change is it?** All pieces in all commits:

| | ripgrep | tokio |
|---|---|---|
| New | 41 % | 34 % |
| Code inside changed | 29 % | 26 % |
| Gone | 13 % | 14 % |
| What it takes or gives changed too | 6 % | 9 % |
| Moved or renamed, and changed a bit | 3 % | 3 % |
| **No change in meaning**: moved, renamed, layout, comments | **8 %** | **14 %** |

Three things we learned:

- **Hiding what doesn't matter is worth less than its makers suggest.** In the last 300 commits it's only 4 % and 7 %. In 580 big tokio commits (20 pieces or more), over half was quiet in only 50.
- **But when it happens, it's everything.** ripgrep's "rustfmt everything" (`0bc4f044`): 483 pieces, and 401 have only new layout or comments. The 82 others are hard to find by eye. tokio's "reorganize I/O driver source" (`ce23db6b`): 25 of 49 pieces only moved.
- **Most of a change is new code.** Old next to new doesn't help there. Order does.

Exact moves are safe. "Renamed and changed a bit" is a guess: we checked 22 by hand, and 3 looked doubtful. One example: `record_schedule_latency` became `start_lifo_poll`, which is another function with a similar inside. So say "looks like it was …".

**Do the parts of a change hang together?** We took commits with 4 to 60 changed pieces (85 in ripgrep, 113 in tokio) and used Strata's own arrows, without tests:

- They fall apart into 2 or 3 groups. The biggest holds 78 % and 69 % of the pieces. So arrows really do give an order.
- Sorted by file name, you meet the user before what it uses in 45 % and 38 % of the pairs. Close to chance.
- After a function changes, a median of 1 caller isn't touched by that commit. For 34 % and 43 % there is none. That list is short enough to always show.

A real example, tokio `fc0d1517`, "coalesce driver unparks". By file name you'd start in `blocking/schedule.rs`, at the end of the story. By arrows: `Shared` (the new member), `Handle::unpark` (new), `Context::has_pending_work`, `Handle::unpark_timer` (new), `Handle::reregister`, then who uses them: `release`, `park`, `schedule`, `wake_by_ref`. That reads like an explanation.

A weak spot: a new ripgrep flag (`f831189d`) gave 16 groups, 14 of them a single tiny function like `In::name_long`. Functions of the same `impl` have to stay together.

#### What Strata gets wrong today [ran]

We made four small edits in a copy of mini-redis and let Strata's reader look at it:

| Edit | What Strata says |
|---|---|
| Deleted the function `run` in `buffered_client.rs` | **Nothing under "Gone".** Its lines only show up as removed next to the type `BufferedClient`. `server.rs` has a `run` too, and `find_gone` in `src/map.rs` compares kind, name and owner, not the file |
| Renamed `Parse::next_int` | `next_int` is gone, `next_number` has one changed line. Nothing says they're the same |
| Moved `is_shutdown` down, inside the same `impl` | Changed completely. And lines are gone from its neighbour `recv`, which nobody touched |
| Split a line in two | 3 lines changed |

And a real one: ripgrep's last commit made a `const` a `static`. Strata shows `FLAGS` as changed and as gone.

The first is a real mistake: "did I throw something away by accident?" gets a wrong answer.

#### What usually changes together

We walked forward through the history. Before each commit we asked: "This piece changes. What else does the past say?" We counted at least 3 times together, and at least half of the time.

| Last commits of | Said something for | Hints that were right | At least one right |
|---|---|---|---|
| tokio (700) | 24 % of changed pieces | **52 %** | 69 % |
| tokio, only pieces in another file without an arrow | 8 % | **50 %** | 54 % |
| ripgrep (300) | 8 % | 40 % | 56 % |
| ripgrep, other file and no arrow | 1 % | 2 of 9 | 2 of 7 times |
| Everything one arrow away | nearly all | **10 % and 9 %** | |

Pairs without an arrow, from today's code:

| Pair | Together | Useful? |
|---|---|---|
| tokio `join!` and `try_join!` | 5 of 5 and 6 | yes: twins |
| tokio `build_current_thread_runtime` and `build_threaded_runtime` | 5 of 7 and 10 | yes: forgetting one is a real bug |
| tokio `MetricsBatch` and `WorkerMetrics` | 4 of 5 and 7 | yes: a new number goes in both |
| tokio `fs::read` and `fs::write` | 3 of 5 and 5 | yes |
| tokio `Driver::new` and `Driver::turn` | 7 of 12 and 11 | a little: same file anyway |
| ripgrep `FLAGS` and `LowArgs` | 4 of 6 and 4 | yes: this is how you add a flag |
| ripgrep `HiArgs::searcher` and the searcher's `Config` | 3 of 3 and 3 | yes: two packages, no arrow |

Hints that were wrong that time still made sense: `stdio` on Windows and `stdio` on Unix (5 of 6 before).

Limits: both projects keep tidy commits, one topic each. With commits called "wip" it will be worse. tokio has 69 such pairs in 5 years, ripgrep 5 in 10 years. A project of a few months has none. Others found the same: too many wrong hints unless you leave out big commits and rare pairs ([guidelines](https://web-backend.simula.no/sites/default/files/publications/files/practical_guidelines_for_change_recommendation_using_association_rule_mining_1.pdf), ten projects).

#### Where do bugs come back?

Commits that say fix, bug, panic, revert and so on: 188 in ripgrep, 445 in tokio. We used the first 70 % of the time to guess where the last 30 % of the fixes would be. Share of later fixes in the top 5 %:

| Sorted by | ripgrep | tokio |
|---|---|---|
| Most fixes before | 20 % | 14 % |
| Most changes before | 19 % | 27 % |
| Simply the longest | 34 % | 13 % |

No winner. In tokio only 8 % of the pieces on the "most fixes" list got another fix. The word "fix" also lies: `cargo fix --edition` counted as three fixes. Google put such a list in front of its developers and saw "[no identifiable change in developer behavior](https://research.google/pubs/does-bug-prediction-support-human-developers-findings-from-a-google-case-study/)".

What is useful is the story of **one** function. ripgrep's `GitignoreBuilder::add_line`: 27 changes, 9 of them fixes, each about one odd line in a `.gitignore`. That's a warning no comment gives you.

#### CodeScene's numbers

- "15 times more bugs in bad code" comes from [its own founder and a colleague](https://arxiv.org/abs/2203.04374). The [follow-up](https://arxiv.org/abs/2401.13407) has three authors from CodeScene and uses the same data. So does the [comparison that it wins](https://arxiv.org/abs/2408.10754): two of three authors are from CodeScene.
- One study from outside: [Cairo University, 2021](https://doi.org/10.3390/s21072329), about security problems in small operating systems. We know its result only from CodeScene's own page and Wikipedia.
- A [2026 study in companies](https://arxiv.org/abs/2607.01850), led from outside, with two CodeScene authors: people found the pictures useful to talk about, together with other views.

No outside team repeated the 15 times. We searched twice.

#### Who knows this code, and how it grew

"Who knows this" counts who wrote it. With AI helpers that says little: the person who merges may not have read it ([an argument, not a study](https://arxiv.org/abs/2606.20882)). In ripgrep 2,144 of 2,496 pieces were only ever changed by one person, so there's little to compare. For one person working alone the answer is always "you".

Growth is easy to compute. tokio's `run_task`: 17 lines, then 41, 60, 87, 115, 153, now 146. Nice to see, but it leads to no action.

### B. Learning a codebase

#### Tours

- **Round one says there's no proof for tours. There is some now, but it's thin.** [LACY](https://arxiv.org/abs/2603.25391): 5 learners at one company. Tours guided by an expert: 83 % right on a quiz. Tours by AI alone: 57 %. Made and tested by the same people.
- [Microsoft's CodeTour test](https://www.ppig.org/files/2022-PPIG-33rd-taylor.pdf): a handful of people, "none of our results are statistically significant". People used a tour to find *where to start*, then left it. CodeTour itself still works, last change in May 2026.
- [26 developers](https://arxiv.org/abs/2607.26987) with tours by AI: they want short texts that don't repeat the code. They trust texts by people more. AI that judged the tours was "unreliable".

**A tour from `main`, by rules only.** We tried it. [ran]

- **mini-redis:** Strata has it already. Press D on `run`: `Db::new`, `Listener::run`, `accept`, `Handler::run`, `Connection::read_frame`, `parse_frame`, `Frame::check`. That's nearly the list in the project's own README. You only have to know that you can.
- **ripgrep:** D on `main` says "1,920 functions". The first cards are about the help text. The search comes 7 cards down.
- Always following the call with the most code behind it gives a better story in ripgrep: `main`, `run`, `search_parallel`, `SearchWorker::search`, a detour through unpacking files, `search_path`, `Searcher::search_path`, …, `ReadByLine::run`. In mini-redis' client it picks `set_expires`, because that's the longest one. A bit random.

So: a way in, not a tour. Nobody can compute the sentence that makes a tour good.

#### "Read this first"

We computed several orders from Strata's links and compared them with what the project itself calls important. For mini-redis: 7 things from its README and introduction. For ripgrep: 13 types picked by hand. 9 are named in the introductions of its packages, 2 in the examples there, and 2 we added.

| Sorted by | mini-redis, in the top 10 | ripgrep, in the top 10 | ripgrep, in the top 20 |
|---|---|---|---|
| PageRank (important = used by important things) | 4 of 7 | **1 of 13** | 3 |
| How many pieces use it | 4 | 3 | 5 |
| **How many other files use it** | **6** | 4 | 4 |
| Arrows in and out | 5 | 4 | 6 |
| The longest | 3 | 6 | 7 |

PageRank's winner in ripgrep is `Category`, a list of headings for the help text. Each of about 110 flags names it. Second is `Tokens`, a detail inside glob matching. `Searcher`, the heart of it all, is 20th.

Why: what's used most is small and shared (`Error`, `LineTerminator`, `Stats`). What you should read first is often made once and used once: `Searcher`, `Standard`, `WalkBuilder`. A [study of five Java projects](https://www.scitepress.org/Papers/2015/54659/54659.pdf) got 45 % of the important classes in the top 10 and 96 % in the top 30, with a tuned version. That's not enough to say "read this first".

**What does work: the project's own words.** Many packages start with a real guide in `//!`. ripgrep's `searcher`: "The principle type in this crate is a `Searcher`, which can be configured and built by a `SearcherBuilder`", and then what a `Sink` is for. Six such texts in ripgrep name at least 18 things on the map. In tokio 47 of 129 do.

**Strata drops nearly all of it.** It keeps the first sentence. The rest isn't in the map at all: we searched for two phrases from the introductions of `searcher` and `matcher`, and found neither. [ran] `searcher/src/lib.rs` isn't on the map at all, because it has no functions of its own. The best page in the package is missing.

#### Tests as examples

- In ripgrep 261 of 699 `pub` functions (37 %) are called straight from a test. In tokio 846 of 2,088 (41 %), in mini-redis 14 of 85. [ran]
- Examples in comments: 6 in ripgrep, 576 in tokio, 18 in mini-redis. So in ripgrep the tests are the examples.
- The hard part is choosing. `RegexMatcher::new` is called by 93 tests. We sorted by "calls the least else, then the shortest" and got `no_match`, 12 lines, a fine example. For `SearcherBuilder::new` we got `scratch`, by its name somebody's trial. A rule can't see that, so always show two or three.
- Rust's own documentation tool can [collect examples too](https://github.com/rust-lang/rust/issues/88791), from the `examples/` folder. Still experimental.
- Limit: ripgrep's tests in `tests/` start the finished program. No arrow goes from there to the code.

#### Quizzes, "I've read this", sharing, printing

- **Quizzes.** Several tools ask you about your own change before it may go in, [for example this one](https://dev.to/islandbytes/i-built-a-merge-gate-that-quizzes-developers-on-their-own-code-changes-heres-why-and-how-5460). In all studies above a quiz *measures* understanding. We found none that shows it *creates* it in code reading.
- **"I've read this".** CodeSee and CodeScape have it. Would the ticks last? In tokio 2 % of the pieces changed in 30 days, 7 % in 90, 17 % in a year. ripgrep: 6 % in a year. [ran] So yes. Nobody tested if it helps you learn.
- **Sharing notes.** Strata's notes live in Strata's own folder, and git ignores them. A colleague never sees them.
- **One page to print.** We looked at the whole map of both projects. mini-redis is five boxes with names. ripgrep is 17 boxes and a lot of lines. Too little to learn from. And a picture is old the next day.

### C. Strata together with AI helpers

#### Do exact links help the helper?

| Who measured | What | Result |
|---|---|---|
| [One outside author](https://arxiv.org/abs/2608.13568), June 2026. Very small: 6 tasks of a kind, Python and TypeScript | A language server (what rust-analyzer is) against text search | Finding a place: **more** cost with exact links (+6 % for the best model, +118 % for the middle one). Only the weakest one saved. Finding all uses: no wrong places (1.00 against 0.76), 19 % more cost. Renaming in many files: text search was better, because comments change too |
| [A university](https://arxiv.org/abs/2611.07286), November 2026, on four known test sets | Five kinds of maps for one small model | Finding the fault: 76 to 83 % against 72 %, and 25 to 39 % less reading. Fixing real problems: **about the same** (44 to 51 % against 49 %), 17 to 26 % less reading. Often slower |
| [Another university](https://arxiv.org/abs/2605.03117) (their own tool), 300 problems | A map with where values go | 22.0 % solved against 17.3 %, with an older, weaker model |
| [The makers of codebase-memory](https://arxiv.org/abs/2603.27277) | Their map against reading files | 10 times less reading, but **worse** answers: 83 % against 92 % |
| [ETH Zurich](https://arxiv.org/abs/2602.11988) | A written overview of the project for the helper | Doesn't solve more, costs over 20 % more. "Repository overviews … are not helpful" |
| [One author](https://arxiv.org/abs/2607.27250), 288 runs | The same question | No difference. Helpers fail at the work itself, not at knowing the project |

Read together: links on demand save reading. A big overview up front is wasted. No clear proof of better code.

**Rust could be different.** The first study says exact links pay off where names are ambiguous. So we counted, for each function something calls: of all lines with `name(`, how many are really this one? [ran]

| | Name shared with another function | Really this one (median) |
|---|---|---|
| mini-redis | 53 % | 50 % |
| ripgrep | 51 % | 56 % |
| tokio | 64 % | **25 %** |

`JoinQueue::spawn` in tokio: text search finds 1,354 lines, 18 are right. That's a good reason to expect a gain. It isn't proof: nobody has tested it for Rust.

**And they can have it already.** At least one well-known helper has an official plugin for rust-analyzer: go to definition, find uses, errors. What Strata would add is what rust-analyzer doesn't answer in one go: everything that leads here, a way from A to B, who *changes* a member, who holds a type, which tests reach it. sem gives [similar answers](https://github.com/Ataraxy-Labs/sem), by its own rules.

#### Does it help you to see what the helper did?

- **What it changed:** yes, and Strata does it already, through git.
- **What it read:** at least five tools light up files as a helper opens them ([one](https://github.com/JamsusMaximus/codemap), [two](https://github.com/patoles/agent-flow), [three](https://alexeyw.github.io/lot-map/)). We found no study and no user who says what they decided because of it. It's nice to watch.
- The closest test is Vibe-GUIDE (round one, file 05): 16 people, about the same understanding in total.

What's missing is smaller: **"since I last looked"**. A helper saves 30 times, perhaps with commits in between. "Since the last commit" is then the wrong question.

#### Risks

| Risk | How real |
|---|---|
| Made-up explanations | Real. Developers saw made-up reasons in AI judgments of tours (26 people, above). Devin's own page warns about it. We found no trustworthy number for how often explanations of whole projects are wrong |
| Private code sent away | Strata itself sends nothing, and should keep it so. If a helper asks Strata, the answer goes where the helper lives. That must be your choice, each time you start it |
| Text in the code that gives orders | Comments and notes go along with the answer. A helper could take them for instructions. Send names and lines, and say that code is data |
| Cost | rust-analyzer's memory is paid already. A second one next to it costs another 2 to 3 GB. Sharing Strata's is a real plus |

**What fits "looked up, never guessed"?**

| Fits | Doesn't |
|---|---|
| Answers from rust-analyzer's links, with file and line | An AI sentence on a box |
| "Changed together 5 of 6 times", with the commits to click | "These belong together" |
| "Looks like it was `next_int`: 95 % the same" | "Renamed", without saying it's a guess |
| Text the project's own people wrote | A summary of that text |
| A tour you wrote, or that a helper wrote into your notes and **you** read and kept | A tour that appears by itself |

---

## 3. Ideas for Strata

### 1. Say what kind of change it is, and fix "Gone"
- **Question:** "What really changed here, and did I lose something?"
- **What you see:** the list on the front page gets groups: *New · Works differently · Takes or gives something else · Moved or renamed · Only looks and comments · Gone*. The last kind of change is folded: "401 only look different". A renamed function says "was `next_int`", and you click for the old text. On the map, only-looks pieces don't glow.
- **Data:** `old_files` in `changes.rs` already fetches the old text, and `outline.rs` already cuts it up. New: compare the code without spaces and comments, per file. An exact match elsewhere is a move. A similar one is "looks like".
- **Hard:** medium. Fixing "Gone" alone (compare per file, and `const` against `static`) is small.
- **Can go wrong:** a wrong "looks like". Show it as a guess, and only above 75 % the same. Code inside macros has to be opened first: tokio wraps many functions in `cfg_rt! { }`.
- **Sure it helps:** high for "Gone", it's wrong today. Medium for the rest: it matters in few commits, but a lot in those.

### 2. Compare with something else than the last commit
- **Question:** "What does this branch do?" and "What happened since I last looked?"
- **What you see:** "Changed since the last commit" becomes a button: *the last commit · main · since you last looked · another commit…*, with the last 20 commits and their titles. All that exists follows: glowing lines, old text, "What can this affect?".
- **Data:** `git merge-base` with main, then the same diff. "Since you last looked": Strata remembers a short fingerprint of every piece when you press "I've seen it all".
- **Hard:** small for main and any commit: `before` in `changes.rs` is already one text. "Since you last looked" is a bit more.
- **Can go wrong:** many changes. 1,000 commits of tokio are 88,530 lines of diff. Then only the groups from idea 1 are useful. It compares with your files as they are now. A branch you don't have checked out would need a copy and a second rust-analyzer (9 to 37 s): not now.
- **Sure it helps:** high. CodeScape, GitHub and every review tool start here.

### 3. Read a change in a good order
- **Question:** "Where do I start, and have I seen all of it?"
- **What you see:** a button "Read it in order". The strip you know from U and D opens, one card per changed piece. What's used comes first, then who uses it. Parts that have nothing to do with each other get a line between them: "Part 2 of 3". Each card has the old and new lines, "2 use it and weren't touched", and the tests that reach it. Space ticks it and goes on. "12 of 34 read" on top. Change a ticked one, and the tick goes.
- **Data:** the links on the map plus idea 1. Pieces of one `impl` stay together. Tests come right after what they test.
- **Hard:** medium. The strip exists.
- **Can go wrong:** circles, where nothing comes first: then follow the file. Many tiny parts, as in `f831189d`.
- **Sure it helps:** medium. People ask for it. The one good test couldn't prove it.

### 4. "Usually changes together"
- **Question:** "What did I forget?" An arrow can't tell you.
- **What you see:** on a function: *Usually changes with: `try_join!`, 5 of 6 times, no arrow between them.* Click for the commits. In a change: "**Maybe forgotten:** `build_threaded_runtime` changed 5 of the 7 times this did." Never a line on the map.
- **Data:** git, plus cutting up old files as in idea 1. It runs after the map is there, 13 to 26 s on one core, and is kept. A new commit adds a moment. Rules: at least 3 times, at least half of the time, no commits with over 20 pieces, no quiet changes, no tests.
- **Hard:** medium. Following pieces through moves and renames is the hard part, and shares code with idea 1.
- **Can go wrong:** half of the hints are wrong for this change. So it's a question, never a warning. Nothing to say in a young project: then show nothing.
- **Sure it helps:** medium to high for old projects with tidy commits, low for the rest. It's the only idea here that shows something no reading of the code can.

### 5. The project's own introduction
- **Question:** "What is this folder, and what should I read first?"
- **What you see:** click a folder. Under its name is the whole `//!` text, with every name in it colored and clickable. On the front page, "Start here": the introductions that exist, and the programs' `main`, each with "Follow it" (that's D).
- **Data:** in the files already. rust-analyzer can say what a name in a comment points to. Otherwise: only when exactly one thing in that package has the name.
- **Hard:** small.
- **Can go wrong:** old texts. They're the project's words, so say where they come from. Files with only a text need a place on the map.
- **Sure it helps:** high. It beat every formula we tried, and it's thrown away today.

### 6. How is this used? A test shows it
- **Question:** "How do I call this?"
- **What you see:** on a function, under "Tests that reach it", first: *Shown by `no_match`, 12 lines*, and two others. Rest on one to read the test. "90 more" below.
- **Data:** already on the map. Only `#[test]` functions that call it directly. Sort by how little else they call, then by length. An example in the comment goes first.
- **Hard:** small.
- **Can go wrong:** 6 in 10 `pub` functions have none. Then the shortest real caller.
- **Sure it helps:** medium to high. No study found, but it's cheap and exact.

### 7. Notes that travel with the project
- **Question:** "How do I give my tour to a colleague?"
- **What you see:** if the project has a `strata.txt`, Strata reads that too. Yours win. A note whose code changed a lot since it was written says so: "the code under this changed on 3 December".
- **Hard:** small. Strata never writes the file: you copy it.
- **Can go wrong:** little. Notes by strangers are text and nothing else: never run anything from them.
- **Sure it helps:** high if there's a team, nothing if there isn't. Guided tours are the only thing in group B with any test behind it.

### 8. The story of one function
- **Question:** "Why is it like this? What went wrong here before?"
- **What you see:** the commits Strata shows now are those that wrote today's lines. Add "all 27 changes". Each opens the old text next to the new.
- **Data:** `git log -L`, 0.02 to 0.07 s. For moves: what idea 4 collected.
- **Hard:** small.
- **Can go wrong:** empty messages. Don't count "fixes".
- **Sure it helps:** medium.

### 9. Let an AI helper ask Strata
- **Question:** "Can my helper find the 18 real callers instead of 1,354 lines?"
- **What you see:** `strata ask leads-to Cart::pay`, and the same as an MCP server (the usual way to give a helper tools), off unless you start it. Six questions: leads here, sets off, a way from A to B, who changes this member, who holds this type, which tests reach it. Answers: file, line, that one line of code. At most 50, and "there are 212 more".
- **Hard:** medium. The ways are in `src/graph.rs` already.
- **Can go wrong:** a helper that never asks, which the first study saw. Private code that goes to the helper's maker.
- **Sure it helps:** low to medium. **First try it by hand:** 10 questions on tokio, with and without, two evenings. Build it only if the answers get better, not only shorter.

---

## 4. Not worth it, and why

- **PageRank or any "most important" list.** See the table: 1 of 13.
- **Where bugs come back, as a map or a list.** Not better than "the long ones", and Google's developers ignored it.
- **A health score.** The numbers behind it come from the seller, and it answers no question about reading.
- **Who knows this code.** One user, and the measure is breaking.
- **Explanations by AI on the map.** Breaks the one rule that sets Strata apart. A helper that writes a draft into your notes, which you read and keep, is fine and needs nothing new.
- **Watching a helper read.** Nice to look at. No decision comes from it. "Since I last looked" is the useful half.
- **Quizzes.** They measure. For one person nobody looks at the score.
- **A page to print.** Too empty from far, too full from near. A tour in `strata.txt` says more.
- **A chart of how a file grew.** Easy, but you do nothing with it.
- **Another branch on the map without checking it out.** A second rust-analyzer and a long wait. `git worktree` and a second Strata do it today.
- **Taking CodeScape's risk score.** Show the facts ("2 use it and weren't touched", "no test gets here"), not a sum of them.

---

## Our order, over all three groups

| | Idea | Why here | Work |
|---|---|---|---|
| 1 | Fix "Gone", then say what kind of change it is (1) | It's wrong today, and 3 and 4 need it | medium |
| 2 | Compare with main, or since you last looked (2) | Cheap, and everything in the review builds on it | small |
| 3 | The project's own introduction, and "Start here" (5) | Best answer to "where do I begin", nearly free | small |
| 4 | Read a change in order, with ticks (3) | The big one for code written by AI | medium |
| 5 | A test shows how it's used (6) | Little work, exact | small |
| 6 | Usually changes together (4) | The only thing the code itself can't say. Needs an older project | medium |
| 7 | Notes that travel with the project (7) | Little work. Only for teams | small |
| 8 | The story of one function (8) | Small step from what exists | small |
| 9 | Let an AI helper ask (9) | Test by hand first | medium |

---

## 5. What we couldn't confirm

- **Whether any of this helps people.** We measured what can be computed and if it's right. Nobody sat in front of it.
- **Our "right" for changing together** means "was in the same commit". It can be right by accident, or wrong because the author forgot it. One big commit can count many times. Hints about pieces that are gone today were left out.
- **The 13 important types of ripgrep** were picked by the same automated reader, after seeing PageRank's list. `Flag` and `RegexMatcher` were our own addition. Someone else would pick others.
- **"Doubtful" renames and "useful" pairs** were judged by one automated reader, not by a developer, on few examples.
- **The other tools weren't run.** Only their manuals were read.
- **Studies.** We read the abstract and some parts, not every page. For IntelliJ and Google only the abstract. Several from 2026 are not yet reviewed by others.
- **How often AI explanations of a whole project are wrong.** Searched once, found no trustworthy number.
- **If rust-analyzer resolves names in comments through the way Strata talks to it.** Not tried.
- **Other limits of the history program:** no merges, it skips files `syn` can't read, and it doesn't see code that other macros write.
