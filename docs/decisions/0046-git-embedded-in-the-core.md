# 0046 — Git embedded in the core

- **Date**: 2026-12-05
- **Status**: accepted

## Context

[0037](0037-two-catalog-stores-git-or-the-service.md) promised a git
store that needs **no `git` installed**: the core was to move to an
embedded library. Until now it ran the `git` command line some ninety
times — `sync.rs` (the learned layer, 0017), `fork.rs` (the reference:
diff, update, proposal), `edit.rs`, `install.rs`, `import.rs`,
`releases.rs` — and the desktop assistant's first two choices (0045)
needed it. Two Rust libraries exist: `git2`, bindings to libgit2, and
gitoxide (`gix`), pure Rust. Checked on 2026-12-05 in gitoxide's
`crate-status.md`: `gix` does not push yet, nor orchestrate a merge or a
rebase.

## Decision

1. **`git2`, fully embedded**: libgit2, OpenSSL and libssh2 built into
   the binary (vendored), so nothing is needed on the machine — on Linux
   now, on macOS and Windows later. A few megabytes more.
2. **One module, `core/src/git.rs`**, through which the whole core goes:
   open, commit a folder, fetch, push, merge, read the reference. **No
   call to the command line remains**, no second path. `forkstify
   merge-learned` stays, for whoever uses git by hand.
3. **The learned layer syncs by a merge, not a rebase** (0017's
   `pull --rebase` replaced): a fetch, then a fast-forward when only one
   side moved, a merge commit when both did. The `learned/` files in
   conflict are merged in the process with `merge_artist`; git's merge
   driver is no longer needed. The history is a little less straight; a
   rebase is what broke a catalog on 2026-10-20.
4. **An update from the reference no longer stops on a card in
   conflict**: mine stays, the reference's is kept aside with a notice —
   the service store's rule (0045, 5). The screen that settles it serves
   both stores.
5. **Authentication**:
   - SSH through the SSH agent, else a key of `~/.ssh` without a
     passphrase;
   - HTTPS through git's credential helper when one is configured, else
     `gh`'s token when `gh` is there, else a token typed in the
     assistant's git step, kept in a file of the profile's state, mode
     0600, as `service.toml` is;
   - `gh` stays optional: forking and opening the pull request on
     GitHub.
6. **The proposal to the reference (`Cp`)** builds its commit in memory,
   on the reference's branch: no worktree apart.
7. **The tests build their repositories with `git2` too**: the suite runs
   without `git` installed.
8. **The order of the migration**, one commit per step: `git.rs` and the
   learned layer's sync; the commit points (edit, harvest, generated
   cards); the clone of the setup and the assistant; `fork.rs`;
   `import.rs`; then the assistant stops asking for `git`.

## Consequences

- `ensure_merge_driver` and the `merge.learned` configuration go; a clone
  that has them is not harmed.
- A merge or a rebase stopped by the command line in an existing clone
  (`MERGE_HEAD`, `rebase-merge`) is still detected and refused, as
  before; the app no longer leaves one behind.
- The build takes longer (libgit2, OpenSSL, libssh2 compiled from
  source) and needs a C compiler in the build images, which they have.
