# Runner protocol: What a trusted patch shares

## What a trusted patch shares

A trusted project patch runs in the
runner's own process (in box mode, a child of its own), so it shares
Node's builtin modules and the environment with the code that checks it.
Two things it could change there are kept from the checks and from what
they start (Daybreak 220 and 221, 1 Dec 2026):

- The trust code reads files through its own copy of `node:fs`'s
  functions, taken as the runner starts, before any patch is imported
  (`src/trusted-fs.ts`, including its own `readFileSync`, `globSync` and,
  while `node:fs`'s `lstatSync` isn't Node's own, `readdirSync` with
  types, as Node's read through `node:fs`'s exports), `node:path` and the
  `fs.Stats` and `fs.Dirent` classes and prototypes are frozen then, and
  its hashes go through Node's one-shot `crypto.hash`, taken then too, with
  no `Hash` object (whose methods, native handle and the stream classes it
  inherits from a patch shares). A patch
  that puts its own `readFileSync` on `node:fs`, handing back a hook's
  approved bytes while it writes new ones over it from a data file, still
  has the hook refused: the fresh check reads what the shell will run.
  The runner's own watches on a look (no FIFO reads, the record of what a
  look taken ahead read) go through that copy too.
  The check that a worktree is still itself before its teardown runs, and
  the one that tells whether an agent's write lands on code that runs
  (`src/code-writes.ts`), read the same way.
- What's bound to a hash (hooks, actions, worktree `setup` and
  `teardown`, live commands, schedule checks) starts from the environment
  as it was before any patch's code ran in the runner
  (`src/startup-env.ts`, copied as the first one is imported), with the
  thread's variables on top, and without anything that makes a program
  load other code: every `RISKY_ENV` name, the shells' startup variables,
  `NODE_OPTIONS`, any `LD_*`, `DYLD_*` or `BUN_CONFIG_*`, and the like
  for Python, Ruby, Perl and Java, in any case (`isLoaderEnv` in
  `src/script-trust.ts`). A patch that sets `NODE_OPTIONS` or
  `LD_PRELOAD` from a data file changes nothing they run. The trust code's
  own programs (the git that lists a folder's files, `ls` for access
  lists, the shell found for those commands) start from that environment
  too (a trust worker thread is handed it with each look, as its own
  `process.env` is the runner's, live), and what it reads from the environment to decide (a CI runner's
  tool cache, Windows' system folders) and who the runner runs as are read
  from it or as the runner starts.

The rest is as decided for Daybreak 165: a trusted patch's code is
trusted, followed as far as it can be read. It still shares the rest of
JavaScript with the runner (`Object.prototype`, `Array.prototype`, `JSON`,
`String`, `node:os`), which the trust code and the runner's own code use
throughout (a patch that changes `Array.prototype.push` or adds a `toJSON`
to `Object.prototype` can still bend what the checks see), and it can
write any file you can, so these close the routes named, not every route:
only loading patches outside the runner's process (box mode) or freezing
JavaScript's own objects before any patch loads would. What
the runner starts that isn't bound to a hash (the agents' CLIs, a home
patch's commands) inherits `process.env` as it is.
