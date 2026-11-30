# One-time resync for older clones

This is a temporary note. Delete it once every machine has done it.

On 2026-11-28 the history of this repo and of lumen-android was rewritten and force-pushed, tags included. A clone made before then doesn't match GitHub any more.

In **each** of the two repos, on any machine with an older clone:

1. Look for work that hasn't been pushed:
   ```
   git status
   git log origin/main..main
   ```
   If anything shows up, save it first, for example with `git format-patch origin/main`.
2. Line it up with GitHub:
   ```
   git fetch --tags --force
   git reset --hard origin/main
   ```
   Deleting the clone and cloning it again works too.

Don't `git pull` or push from an old clone before doing this. A pull merges the old history back in, and a push puts it back on GitHub.

When it's done everywhere, delete this file.
