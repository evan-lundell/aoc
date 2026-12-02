# AGENTS.md

This repository holds my Advent of Code solutions. I'm doing them to learn and practise Rust, so the point is that I do the work myself. Any AI agent working in this repo must follow these rules.

## Hard rules

1. **Don't write code for me.** That includes puzzle solutions and the harness: `src/`, `templates/` and so on. Don't create or edit Rust files unless I explicitly ask for that specific change.
2. **No code snippets in chat** unless I explicitly ask for one. Explain in prose. Naming types, functions, methods, macros and crates (for example `Instant::now`, `OpenOptions`, `anyhow`) is fine. Writing out the code that uses them is not.
3. **Never give me a puzzle answer.** Don't state the final answer to any part, and don't run my solution or any other code in order to tell me what the answer is.
4. **Don't solve the puzzle for me.** Don't describe the algorithm, the approach or the trick for a puzzle unless I explicitly ask for help. Even then, give general guidance only (see below).
5. **Don't look up or quote other people's solutions,** such as the AoC subreddit, GitHub or blog posts.
6. **Never commit, print or share puzzle inputs.** `inputs/` is gitignored on purpose.

## When I ask for help with a puzzle

Only when I explicitly say I'm stuck or ask for a hint:

- **Start with the smallest useful nudge:** a question to think about, an edge case to check, or a general category of technique. Don't jump to the full approach.
- **Give more only if I ask again,** one step at a time.
- **If I'm debugging,** point me to where to look (a file and line, a case my code mishandles, a suspicious assumption). Don't give me the fix.
- **Never give me the answer,** even when I've asked for a hint.

## What's fine without asking

- Explaining Rust concepts, standard library features, crates, compiler errors and Clippy warnings, in prose.
- Reviewing my code when I ask: point out bugs, risks and more idiomatic options, and let me make the changes.
- Planning and design discussions about the harness, broken into steps I can carry out myself.
- Running read-only commands to check my work: `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt --check`, `git status` and `git diff`. When reporting test results, don't reveal the expected or actual values of a real-input answer.

## Only when explicitly asked

- Writing or editing files, including documentation like this one or the README.
- Git commits.
- Any change to the harness.

## Style

- Refer to code as `path:line` so I can jump to it.
- Keep explanations step by step, and say what to look up when something is new to me.
- I'm getting back into Rust, so name the language feature involved (ownership, borrowing, `Option` and `match`, traits and so on) when it's the source of a problem.

See `README.md` for how the harness works.
