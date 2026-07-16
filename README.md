# RepoTrace

RepoTrace is a local-first Rust developer-tooling project that starts as a build-log analyzer and gradually grows into a dependency/impact-analysis tool. The point is to learn LeetCode-style patterns through meaningful product features instead of isolated fake problems.

## Long-term product idea:
Model a codebase as files/build targets/tests/proofs connected by dependencies. Eventually answer questions like: what changed, what failed, what depends on what, what tests/proofs should rerun, whether there are cycles, and what the shortest explanation path is from a changed file to a failing target.# repo-trace
