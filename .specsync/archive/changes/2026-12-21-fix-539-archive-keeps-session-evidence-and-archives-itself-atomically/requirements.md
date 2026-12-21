---
change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
artifact: requirements
---

# Requirements

## REQ-cli-089 — Session archives keep every record (chough #539)

As an operator whose sessions carry evidence folders, I want archiving to
preserve every record file, so that a routine archive never silently deletes
history I can only recover from git.

### Acceptance criteria

1. Archiving a session whose directory holds files beyond `session.md` moves
   the whole directory into `.chough/archive/sessions/<id>/` byte-for-byte
   (evidence/ included) or refuses naming the files; silent deletion is gone.
2. The archive step records itself: chough makes its own single commit for the
   move, or writes a pending-marker when it cannot commit, so unrelated
   auto-commits can no longer capture partial chough-record deletions.
3. `chough doctor --fix` lists every path it moves or deletes, one line each,
   before acting.
4. `chough next` routes a pending archive move to a review action naming the
   paths, instead of telling anyone to delete.
5. `chough doctor --leaks` flags archived sessions that left unreferenced
   files behind, naming them.

### Out of scope

- Third-party auto-commit behavior outside chough (fledge #551's family).
- Any new archive format beyond plain directories of markdown (constraint).
