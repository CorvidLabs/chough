---
change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
artifact: context
---

# Context

Found in a fresh-eyes audit of #472 (REQ-cli-079): `ephemeral_tmp_path_findings`
matched the substring "slash tmp slash" anywhere in an evidence file, so a
project-relative path such as a `tmp` folder under the project or under `target`
was reported as an ephemeral system temp path. Reproduced with the 091fe723 build on
a scratch repository: an evidence file naming only relative `tmp` folders produced
the advisory.
