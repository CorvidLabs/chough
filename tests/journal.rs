//! The knowledge journal and its feed (REQ-records-011, KNOW-33): one short post per
//! finished session, written by create-new and never rewritten, `chough journal add`
//! for any other post, and an Atom feed regenerated with identical bytes.
#![cfg(unix)]

mod common;

use common::Fixture;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

const ZERO: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const PR: &str = "https://example.invalid/SYNTHETIC-org/SYNTHETIC-repo/pull/7";
const ARCHIVE: &str = ".specsync/archive/changes/2026-05-01-c1";

/// One archived native change, c1, a stub `specsync` reporting it archived and
/// authenticated, and the checkpoint at accept on c1 with a PR, so `stage advance` moves
/// into done. The Goal holds a paragraph longer than a post may carry.
fn at_accept() -> Fixture {
    let fixture = Fixture::new();
    fixture.write(".specsync/config.toml", "specs_dir = \"specs\"\n");
    fixture.write(
        "bin/specsync",
        "#!/bin/sh\nprintf '{\"summary\":{\"id\":\"%s\",\"state\":\"archived\",\"approval_valid\":true,\"correction_valid\":true,\"terminal_evidence\":{\"validity\":\"authenticated-history\"}},\"acceptance_entries\":[]}\\n' \"$3\"\n",
    );
    fixture.executable("bin/specsync");
    fixture.hi_stand_in();
    fixture.write(
        &format!("{ARCHIVE}/finalization.json"),
        &format!(
            "{{\"schema_version\": 2, \"change_id\": \"c1\", \"timestamp\": 100, \"implementation_commit\": \"{}\"}}\n",
            "1".repeat(40)
        ),
    );
    fixture.write(
        &format!("{ARCHIVE}/verification.json"),
        &serde_json::to_string_pretty(&json!({
            "commit": "2".repeat(40),
            "passed": true,
            "requirement_ids": ["REQ-cli-001"],
            "acceptance_manifest": {"schema_version": 1, "entries": [
                {"path": "specs/cli/cli.spec.md", "kind": "file", "payload_digest": ZERO}
            ]},
        }))
        .unwrap(),
    );
    fixture.write(
        &format!("{ARCHIVE}/change.md"),
        &format!(
            "---\nid: c1\nstate: archived\nbase_commit: {}\n---\n\n# Title of c1\n\n## Intent\n\nx\n\n## Acceptance Criteria\n\n- c1 works\n",
            "3".repeat(40)
        ),
    );
    fixture.init();
    fixture.set_front("stage", "accept");
    fixture.set_front("native_change", "c1");
    fixture.set_front("pr", PR);
    let file = fixture.session_file();
    let text = fixture.read(&file);
    let long =
        "The SYNTHETIC change shipped and every case passed on the recorded revision. ".repeat(30);
    let goal = format!("## Goal\n\n{}\n\n", long.trim_end());
    let (head, rest) = text.split_once("## Goal\n").expect("a Goal section");
    let rest = rest
        .find("\n## ")
        .map_or(String::new(), |at| rest[at + 1..].to_string());
    fixture.write(&file, &format!("{head}{goal}{rest}"));
    fixture.commit("fixture");
    fixture
}

/// Add `lines` to the end of section `heading` of the session file, as a person would.
fn add_to_section(fixture: &Fixture, heading: &str, lines: &str) {
    let file = fixture.session_file();
    let text = fixture.read(&file);
    let start = text
        .find(&format!("## {heading}\n"))
        .unwrap_or_else(|| panic!("no {heading} section"));
    let end = text[start + 3..]
        .find("\n## ")
        .map_or(text.len(), |at| start + 3 + at + 1);
    let section = text[start..end].trim_end();
    fixture.write(
        &file,
        &format!("{}{section}\n{lines}\n{}", &text[..start], &text[end..]),
    );
}

/// The move into done, returning the post's path and text and the story's text.
fn advance_to_done(fixture: &Fixture) -> (String, String, String) {
    let moved = fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(
        moved["applied"]["journal_post"]["status"], "written",
        "{moved:#}"
    );
    let post = moved["applied"]["journal_post"]["post"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let id = moved["applied"]["session_archive"]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let story = fixture.read(&format!(".chough/archive/sessions/{id}.md"));
    let text = fixture.read(&post);
    (post, text, story)
}

/// Every file under `relative`, with its bytes.
fn tree(fixture: &Fixture, relative: &str) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut stack = vec![fixture.root().join(relative)];
    while let Some(folder) = stack.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let name = path
                    .strip_prefix(fixture.root())
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                found.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    found
}

/// The front matter and body of a post.
/// The first paragraph of a post's body after its `# <title>` line.
fn opening(body: &str) -> &str {
    body.lines()
        .find(|line| !line.trim().is_empty() && !line.starts_with("# "))
        .unwrap_or_default()
}

fn split(text: &str) -> (&str, &str) {
    text.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .expect("a post starts with front matter")
}

/// The value of a scalar front matter field, unquoted.
fn field(front: &str, key: &str) -> String {
    front
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key}: ")))
        .map(|value| value.trim().trim_matches('"').to_string())
        .unwrap_or_default()
}

/// The items of a list front matter field, written inline (`[a, b]`) or as a block.
fn items(front: &str, key: &str) -> Vec<String> {
    let inline = field(front, key);
    if let Some(list) = inline
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return list
            .split(", ")
            .filter(|item| !item.is_empty())
            .map(|item| item.trim_matches('"').to_string())
            .collect();
    }
    front
        .lines()
        .skip_while(|line| *line != format!("{key}:"))
        .skip(1)
        .map_while(|line| line.strip_prefix("  - "))
        .map(|item| item.trim_matches('"').to_string())
        .collect()
}

/// Every relative target of a Markdown link in `text`.
fn relative_links(text: &str) -> Vec<String> {
    text.split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(target, _)| target.to_string()))
        .filter(|target| !target.starts_with("http://") && !target.starts_with("https://"))
        .collect()
}

/// A small well-formedness check, since the crate takes no XML dependency: one root, every
/// tag closed in order, attributes quoted, and text holding only escaped `&` and no `<`.
fn well_formed(xml: &str) -> Result<(), String> {
    let mut rest = xml
        .strip_prefix("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n")
        .ok_or("no XML declaration")?;
    let mut open: Vec<String> = vec![];
    let mut roots = 0;
    while let Some(at) = rest.find('<') {
        let text = &rest[..at];
        for (index, _) in text.match_indices('&') {
            let entity = &text[index..];
            if !["&amp;", "&lt;", "&gt;", "&quot;", "&apos;"]
                .iter()
                .any(|known| entity.starts_with(known))
            {
                return Err(format!("unescaped & in {text:?}"));
            }
        }
        if open.is_empty() && !text.trim().is_empty() {
            return Err(format!("text outside the root: {text:?}"));
        }
        let end = rest[at..].find('>').ok_or("an unclosed tag")? + at;
        let tag = &rest[at + 1..end];
        if tag.contains('<') {
            return Err(format!("< inside a tag: {tag:?}"));
        }
        if tag.matches('"').count() % 2 != 0 {
            return Err(format!("an unquoted attribute: {tag:?}"));
        }
        if let Some(name) = tag.strip_prefix('/') {
            if open.pop().as_deref() != Some(name) {
                return Err(format!("</{name}> closes nothing open"));
            }
        } else {
            let name = tag
                .trim_end_matches('/')
                .split_whitespace()
                .next()
                .ok_or("an empty tag")?
                .to_string();
            if open.is_empty() {
                roots += 1;
            }
            if !tag.ends_with('/') {
                open.push(name);
            }
        }
        rest = &rest[end + 1..];
    }
    if !open.is_empty() || roots != 1 || !rest.trim().is_empty() {
        return Err(format!("{roots} roots, still open: {open:?}"));
    }
    Ok(())
}

/// REQ-records-011, TC-records-journal-and-feed: the move into done writes one `shipped`
/// post within 1,200 bytes that links the PR, the archived story and the change's archive
/// folder, and the librarian defers the vault rebuild to release, so the feed
/// and the index list it once the vault is rebuilt.
#[test]
fn done_writes_a_short_post_and_the_feed_lists_it() {
    let fixture = at_accept();
    // An objective longer than a post may carry: the body opens with it (#344), cut at a
    // sentence end, and its title is still the text before its first `: `.
    let long = format!(
        "Ship a focused change: {}",
        "The SYNTHETIC change shipped and every case passed on the recorded revision. "
            .repeat(30)
            .trim_end()
    );
    fixture.ok(&["checkpoint", "--objective", &long]);
    let moved = fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(moved["stage"]["current"], "done", "{moved:#}");
    let id = moved["applied"]["session_archive"]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let story = format!(".chough/archive/sessions/{id}.md");
    assert!(fixture.exists(&story), "{moved:#}");
    let post = &moved["applied"]["journal_post"];
    assert_eq!(post["status"], "written", "{moved:#}");
    let path = post["post"].as_str().unwrap_or_default().to_string();
    assert!(
        path.starts_with("knowledge/journal/") && path.ends_with(".md"),
        "{moved:#}"
    );
    let name = path
        .trim_start_matches("knowledge/journal/")
        .trim_end_matches(".md")
        .to_string();
    let text = fixture.read(&path);
    let (front, body) = split(&text);
    assert_eq!(field(front, "id"), name, "{text}");
    assert_eq!(field(front, "type"), "journal", "{text}");
    assert_eq!(field(front, "kind"), "shipped", "{text}");
    assert_eq!(field(front, "title"), "Ship a focused change", "{text}");
    assert_eq!(field(front, "record"), story, "{text}");
    assert!(name.starts_with(&field(front, "date")), "{text}");
    assert_eq!(
        items(front, "tags"),
        ["chough/journal", "chough/shipped"],
        "{text}"
    );
    assert_eq!(
        items(front, "links"),
        [PR.to_string(), story.clone(), format!("{ARCHIVE}/")],
        "{text}"
    );
    // The body is short, cut at a sentence end, and the story holds the full record.
    assert!(body.len() <= 1_200, "{} bytes: {body}", body.len());
    let paragraph = opening(body);
    assert!(
        paragraph.starts_with("Ship a focused change: The SYNTHETIC change"),
        "the body does not open with the objective: {body}"
    );
    assert!(paragraph.ends_with("revision."), "{paragraph}");
    assert!(paragraph.len() < long.len(), "{paragraph}");
    assert!(
        body.contains(&format!("[the pull request]({PR})")),
        "{body}"
    );
    for target in relative_links(body) {
        let resolved = Path::new("knowledge/journal").join(&target);
        assert!(
            fixture.root().join(&resolved).exists(),
            "{target} does not resolve from the post"
        );
    }
    // The librarian refreshes the vault at release, not at closeout, so the
    // release task rebuilds before the check that names them.
    fixture.ok(&["library", "index"]);
    let feed = fixture.read("knowledge/journal/feed.xml");
    well_formed(&feed).unwrap_or_else(|error| panic!("{error}: {feed}"));
    assert!(
        feed.contains(&format!("<id>urn:chough:journal:{name}</id>")),
        "{feed}"
    );
    assert!(
        feed.contains("<title>Ship a focused change</title>"),
        "{feed}"
    );
    let index = fixture.read("knowledge/index.md");
    assert!(
        index.contains(&format!("[Ship a focused change](journal/{name}.md)")),
        "{index}"
    );
    assert_eq!(
        moved["applied"]["librarian_index"]["status"], "deferred",
        "{moved:#}"
    );
    fixture.ok(&["library", "index", "--check"]);
}

/// REQ-records-011, TC-records-done-touches-only-its-own-post: around the move into done,
/// nothing under `knowledge/` changes but the new post; the librarian refreshes the vault
/// at release, not here, so the generated files are not touched.
#[test]
fn done_changes_no_knowledge_file_but_its_own_post() {
    let fixture = at_accept();
    fixture.write(
        "knowledge/journal/2026-01-02-an-earlier-post.md",
        "---\nid: 2026-01-02-an-earlier-post\ntitle: \"An earlier post\"\ntype: journal\ntags:\n  - chough/journal\ndate: 2026-01-02\nkind: learned\nlinks: []\n---\n\n# An earlier post\n\nA person rewrote this paragraph by hand.\n",
    );
    fixture.write(
        "knowledge/lessons/2026-01-03-a-lesson.md",
        "---\nid: 2026-01-03-a-lesson\ntitle: \"A lesson\"\ntype: lesson\ntags: []\ndate: 2026-01-03\napplies_to: []\nsource: \"\"\n---\n\n# A lesson\n",
    );
    fixture.write("knowledge/briefs/brief.md", "A brief kept as it is.\n");
    // An earlier finished session, so the index already links the archived stories.
    fixture.write(
        ".chough/archive/sessions/2026-01-01-earlier.md",
        "---\nid: 2026-01-01-earlier\n---\n\n# Earlier\n\nClosed 2026-01-01: done.\n",
    );
    fixture.ok(&["library", "index"]);
    fixture.commit("vault");
    let before = tree(&fixture, "knowledge");
    let moved = fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(moved["stage"]["current"], "done", "{moved:#}");
    let post = moved["applied"]["journal_post"]["post"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let after = tree(&fixture, "knowledge");
    let created: Vec<&String> = after
        .keys()
        .filter(|key| !before.contains_key(*key))
        .collect();
    assert_eq!(created, [&post], "{moved:#}");
    let removed: Vec<&String> = before
        .keys()
        .filter(|key| !after.contains_key(*key))
        .collect();
    assert!(removed.is_empty(), "{removed:?}");
    let changed: Vec<&String> = before
        .keys()
        .filter(|key| after.get(*key).is_some_and(|bytes| *bytes != before[*key]))
        .collect();
    // The move into done writes no generated file: the librarian refreshes the vault at
    // release, not here.
    assert!(
        changed.is_empty(),
        "the move into done touched {changed:?}, not only its own post"
    );
    fixture.ok(&["library", "index"]);
    fixture.ok(&["library", "index", "--check"]);
}

/// REQ-records-011: `chough journal add` writes a post of each kind, and a body over
/// 1,200 bytes, an unknown kind or a link to nothing is refused with nothing written.
#[test]
fn journal_add_writes_a_post_of_each_kind_and_refuses_an_oversized_body() {
    let fixture = Fixture::new();
    fixture.init();
    // A link names a project path Git tracks (K4), so the index it links is committed.
    fixture.commit("init");
    for kind in ["shipped", "closed", "intent", "spec", "broke", "learned"] {
        let out = fixture.ok(&[
            "journal",
            "add",
            "--kind",
            kind,
            "--title",
            &format!("A SYNTHETIC {kind} post"),
            "--body",
            "One short paragraph.",
            "--link",
            "knowledge/index.md",
            "--link",
            PR,
        ]);
        let path = out["post"].as_str().unwrap_or_default().to_string();
        let text = fixture.read(&path);
        let (front, body) = split(&text);
        assert_eq!(field(front, "kind"), kind, "{text}");
        assert_eq!(field(front, "type"), "journal", "{text}");
        assert_eq!(
            items(front, "tags"),
            ["chough/journal".to_string(), format!("chough/{kind}")]
        );
        assert_eq!(
            items(front, "links"),
            ["knowledge/index.md".to_string(), PR.to_string()]
        );
        assert!(
            body.contains("[knowledge/index.md](../../knowledge/index.md)"),
            "{body}"
        );
        assert!(
            fixture
                .read("knowledge/journal/feed.xml")
                .contains(&format!("<category term=\"{kind}\"/>"))
        );
    }
    let before = tree(&fixture, "knowledge");
    let oversized = "x".repeat(1_201);
    for (args, says) in [
        (
            vec![
                "--kind", "learned", "--title", "Too long", "--body", &oversized,
            ],
            "1201 bytes",
        ),
        (
            vec!["--kind", "news", "--title", "Unknown", "--body", "x"],
            "not a journal kind",
        ),
        (
            vec![
                "--kind",
                "learned",
                "--title",
                "Dangling",
                "--body",
                "x",
                "--link",
                "SYNTHETIC/missing.md",
            ],
            "neither an http(s) URL",
        ),
    ] {
        let mut command = vec!["journal", "add"];
        command.extend(args);
        let error = fixture.fails(&command);
        assert!(error.contains(says), "{error}");
    }
    let exactly = "y".repeat(1_200);
    fixture.ok(&[
        "journal", "add", "--kind", "learned", "--title", "Exactly", "--body", &exactly,
    ]);
    let mut after = tree(&fixture, "knowledge");
    after.retain(|path, _| !path.contains("-exactly"));
    after.insert(
        "knowledge/index.md".into(),
        before["knowledge/index.md"].clone(),
    );
    after.insert(
        "knowledge/journal/feed.xml".into(),
        before["knowledge/journal/feed.xml"].clone(),
    );
    assert_eq!(after, before, "a refused post wrote something");
}

/// REQ-records-011: a post name that already exists is never overwritten, and a person's
/// edit to a post survives `library index`.
#[test]
fn an_existing_post_is_never_overwritten_and_a_persons_edit_is_kept() {
    let fixture = Fixture::new();
    fixture.init();
    let add = || {
        fixture.ok(&[
            "journal",
            "add",
            "--kind",
            "learned",
            "--title",
            "Same title",
            "--body",
            "First.",
        ])["post"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let first = add();
    let edited = fixture
        .read(&first)
        .replace("First.", "Edited by a person.");
    fixture.write(&first, &edited);
    let second = add();
    assert_ne!(first, second);
    assert_eq!(fixture.read(&first), edited);
    fixture.ok(&["library", "index"]);
    assert_eq!(fixture.read(&first), edited);
    assert!(fixture.read(&second).contains("First."));
}

/// REQ-records-011, REQ-cli-047: the feed regenerates with identical bytes, `--check`
/// ignores line endings, and fails naming the feed after a hand edit.
#[test]
fn the_feed_regenerates_identically_and_check_names_it_after_a_hand_edit() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.ok(&[
        "journal",
        "add",
        "--kind",
        "spec",
        "--title",
        "A & B <c>",
        "--body",
        "Escaped.",
    ]);
    let feed = "knowledge/journal/feed.xml";
    let first = fixture.read(feed);
    well_formed(&first).unwrap_or_else(|error| panic!("{error}: {first}"));
    assert!(
        first.contains("<title>A &amp; B &lt;c&gt;</title>"),
        "{first}"
    );
    fixture.ok(&["library", "index"]);
    assert_eq!(fixture.read(feed), first);
    fixture.write(feed, &first.replace('\n', "\r\n"));
    fixture.ok(&["library", "index", "--check"]);
    fixture.write(feed, &first.replace("Project journal", "Edited"));
    let error = fixture.fails(&["library", "index", "--check"]);
    assert!(error.contains(feed), "{error}");
    fixture.ok(&["library", "index"]);
    assert_eq!(fixture.read(feed), first);
}

/// #427: an empty journal post, as a write cut off by a full disk or a size limit
/// leaves one, is named as empty with its way out by `library index --check` and
/// doctor; the rebuild names it on stderr without refusing, so a session close over a
/// tree holding one still succeeds, and the post is never quietly carried as an entry
/// whose title is gone.
#[test]
fn an_empty_journal_post_is_named_by_check_doctor_and_the_rebuild() {
    let fixture = Fixture::new();
    fixture.init();
    let added = fixture.ok(&[
        "journal",
        "add",
        "--kind",
        "learned",
        "--title",
        "A probe post",
        "--body",
        "Its body",
    ]);
    let post = added["post"].as_str().unwrap().to_string();
    fixture.ok(&["library", "index"]);
    fixture.ok(&["library", "index", "--check"]);
    fixture.write(&post, "");
    let error = fixture.fails(&["library", "index", "--check"]);
    assert!(error.contains(&post), "{error}");
    assert!(error.contains("is empty"), "{error}");
    assert!(
        error.contains("remove it, then run the command that writes it again"),
        "{error}"
    );
    // The rebuild names it on stderr and still exits 0.
    let output = fixture.run(&["library", "index"]);
    assert!(output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(&post),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // Doctor names the empty post as a finding with no fix.
    let output = fixture.run(&["doctor"]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let finding = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["kind"] == "empty_journal_post")
        .unwrap_or_else(|| {
            panic!(
                "no empty_journal_post finding: {}",
                String::from_utf8_lossy(&output.stdout)
            )
        });
    assert_eq!(finding["target"], post, "{finding}");
    assert_eq!(
        finding["fix"], "none: remove the empty post, then run the command that writes it again",
        "{finding}"
    );
    // Removed and written again, the post is named with its title once more.
    std::fs::remove_file(fixture.root().join(&post)).unwrap();
    fixture.ok(&["library", "index"]);
    let output = fixture.run(&["doctor"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// REQ-records-011: a session closed without done gets a `closed` post.
#[test]
fn a_session_closed_without_done_gets_a_closed_post() {
    let fixture = Fixture::new();
    fixture.init();
    let key = fixture.active_id();
    let closed: Value = fixture.ok(&["session", "close", &key, "--reason", "SYNTHETIC reason"]);
    let post = &closed["journal_post"];
    assert_eq!(post["status"], "written", "{closed:#}");
    let text = fixture.read(post["post"].as_str().unwrap_or_default());
    let (front, _) = split(&text);
    assert_eq!(field(front, "kind"), "closed", "{text}");
    assert_eq!(
        closed["librarian_index"]["status"], "deferred",
        "{closed:#}"
    );
    // #490: the deferred refresh names the command that performs it, so the agent is
    // never left guessing what refreshes the vault at release.
    let hint = closed["librarian_index"]["hint"]
        .as_str()
        .unwrap_or_default();
    assert!(hint.contains("chough library index"), "{closed:#}");
    // The librarian refreshes the vault at release, not here, so the release task
    // rebuilds before the check passes.
    fixture.ok(&["library", "index"]);
    fixture.ok(&["library", "index", "--check"]);
}

/// REQ-records-011: with the librarian off, neither done nor `session close` writes a post.
#[test]
fn the_librarian_off_writes_no_post() {
    let fixture = at_accept();
    fixture.ok(&[
        "pref",
        "set",
        "librarian",
        "off",
        "--source",
        "Human: SYNTHETIC no librarian here",
    ]);
    let _ = std::fs::remove_dir_all(fixture.root().join("knowledge"));
    let moved = fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(
        moved["applied"]["journal_post"]["status"], "skipped",
        "{moved:#}"
    );
    assert!(!fixture.exists("knowledge"));
    assert!(
        fixture
            .fails(&[
                "journal", "add", "--kind", "learned", "--title", "x", "--body", "x"
            ])
            .contains("librarian is off")
    );
}

/// Run Git in the fixture and report whether it succeeded.
fn git_succeeds(fixture: &Fixture, args: &[&str]) -> bool {
    std::process::Command::new("git")
        .current_dir(fixture.root())
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}

/// REQ-cli-047: with `merge=chough-generated` declared, two branches that each add a post
/// conflict in `index.md` and `feed.xml` under Git's text merge, and merge clean with the
/// driver set up: the merged feed is ours byte for byte and parses; the merged sources have
/// gained the other branch's post, so the strict check fails until the release task rebuilds
/// them, and then lists both posts.
#[test]
fn two_branches_that_each_add_a_post_merge_clean_with_the_generated_driver() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.write(
        ".gitattributes",
        "knowledge/index.md merge=chough-generated\nknowledge/journal/feed.xml merge=chough-generated\n",
    );
    fixture.commit("base");
    let add = |title: &str| {
        fixture.ok(&[
            "journal",
            "add",
            "--kind",
            "learned",
            "--title",
            title,
            "--body",
            "One line.",
        ])["post"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    fixture.git(&["checkout", "-b", "theirs"]);
    let theirs = add("Their SYNTHETIC post");
    fixture.commit("their post");
    fixture.git(&["checkout", "main"]);
    let ours = add("Our SYNTHETIC post");
    fixture.commit("our post");
    let feed = "knowledge/journal/feed.xml";
    let ours_feed = fixture.read(feed);

    // Without the driver set up, Git falls back to its text merge and conflicts.
    assert!(!git_succeeds(&fixture, &["merge", "--no-edit", "theirs"]));
    fixture.git(&["merge", "--abort"]);

    fixture.git(&[
        "config",
        "--local",
        "merge.chough-generated.driver",
        &format!("'{}' library merge %O %A %B", env!("CARGO_BIN_EXE_chough")),
    ]);
    fixture.git(&["merge", "--no-edit", "theirs"]);
    assert_eq!(fixture.read(feed), ours_feed, "the driver keeps ours");
    well_formed(&fixture.read(feed)).unwrap_or_else(|error| panic!("{error}"));
    assert!(fixture.exists(&ours) && fixture.exists(&theirs));
    // The merged sources have gained the other branch's post, so the kept file is stale
    // against them and the strict check fails until the rebuild writes both posts.
    let error = fixture.fails(&["library", "index", "--check"]);
    assert!(error.contains(feed), "{error}");
    fixture.ok(&["library", "index"]);
    fixture.ok(&["library", "index", "--check"]);
    let rebuilt = fixture.read(feed);
    for post in [&ours, &theirs] {
        let name = post
            .trim_start_matches("knowledge/journal/")
            .trim_end_matches(".md");
        assert!(
            rebuilt.contains(&format!("urn:chough:journal:{name}<")),
            "{rebuilt}"
        );
    }
    well_formed(&rebuilt).unwrap_or_else(|error| panic!("{error}"));
}

/// REQ-cli-047: the driver keeps ours byte for byte with the librarian off too, and
/// refuses when Git did not hand it a file.
#[test]
fn library_merge_keeps_ours_and_refuses_a_missing_file() {
    let fixture = Fixture::new();
    fixture.write("base.xml", "base\n");
    fixture.write("ours.xml", "ours\r\n");
    fixture.write("theirs.xml", "theirs\n");
    // Git hands the driver paths from the repository root; here they are absolute.
    let path = |name: &str| fixture.root().join(name).to_string_lossy().into_owned();
    let (base, ours, theirs) = (path("base.xml"), path("ours.xml"), path("theirs.xml"));
    let out = fixture.run(&["library", "merge", &base, &ours, &theirs]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    assert_eq!(fixture.read("ours.xml"), "ours\r\n");
    assert_eq!(fixture.read("theirs.xml"), "theirs\n");
    // An absolute path under the temporary root is named by what it holds, never shown
    // (REQ-records-006); Git hands the driver relative paths, which are shown.
    let error = fixture.fails(&["library", "merge", &base, &path("gone.xml"), &theirs]);
    assert!(error.contains("is not a file"), "{error}");
}

/// REQ-cli-044, KNOW-14, KNOW-33 (BUG-journal-add-link-accepts-untracked-ignored-and-git-paths-which-are-dead-2adf94a75196d7f71102d782):
/// `journal add --link` takes an http(s) URL or a project path Git tracks, a file or a
/// folder holding one, so every link resolves in a clone. A path under `.git/`, an
/// ignored path (even one forced into the index), an untracked file and a missing path
/// are refused, naming a project path, and the refusal writes nothing.
#[test]
fn journal_links_name_only_project_paths_git_tracks() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.write(".gitignore", "SYNTHETIC-ignored.log\n");
    fixture.write("SYNTHETIC-ignored.log", "forced into the index\n");
    fixture.commit("init");
    fixture.git(&["add", "-f", "SYNTHETIC-ignored.log"]);
    fixture.commit("force-add an ignored file");
    fixture.write("SYNTHETIC-untracked.md", "never committed\n");
    let add = |title: &str, link: &str| {
        let args = [
            "journal", "add", "--kind", "learned", "--title", title, "--body", "x", "--link", link,
        ];
        fixture.run(&args)
    };
    for (title, link) in [
        ("Tracked file", "specs/cli/requirements.md"),
        ("Tracked folder", "specs"),
        ("A URL", PR),
    ] {
        let output = add(title, link);
        assert!(
            output.status.success(),
            "{link}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let before = tree(&fixture, "knowledge");
    for link in [
        ".git/config",
        ".chough/local/active-session",
        "SYNTHETIC-ignored.log",
        "SYNTHETIC-untracked.md",
        "SYNTHETIC/missing.md",
    ] {
        let output = add("Refused link", link);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{link} was accepted");
        assert!(
            error.contains("neither an http(s) URL nor a project path Git tracks"),
            "{link}: {error}"
        );
        assert_eq!(
            tree(&fixture, "knowledge"),
            before,
            "{link} wrote something"
        );
    }
}

/// The value of a Git config key in the fixture's repository, or "" when it is unset.
fn git_config(fixture: &Fixture, key: &str) -> String {
    let output = std::process::Command::new("git")
        .current_dir(fixture.root())
        .args(["config", "--local", "--get", key])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// Run Git with this build's `chough` first on PATH, as a person's shell would find it,
/// and report whether it succeeded.
fn git_with_chough(fixture: &Fixture, args: &[&str]) -> bool {
    let bin = Path::new(env!("CARGO_BIN_EXE_chough")).parent().unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    std::process::Command::new("git")
        .current_dir(fixture.root())
        .env("PATH", path)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}

/// REQ-cli-047, DRIVE-12 (BUG-a-project-as-chough-init-leaves-it-conflicts-on-knowledge-index-md-and-4390e553d9921f2d81c48108):
/// in a Git repository, `chough init` declares Chough's merge attributes and sets both
/// drivers in the clone's local Git config, so two branches that each add a post merge
/// clean with no hand setup; one `library index` then makes `--check` pass and lists both.
#[test]
fn init_sets_up_the_merge_drivers_so_two_branches_merge_clean() {
    let fixture = Fixture::new();
    fixture.git(&["init"]);
    let out = fixture.ok(&[
        "init",
        "--objective",
        "Ship a focused change",
        "--module",
        "cli",
    ]);
    let attributes = fixture.read(".gitattributes");
    for line in [
        ".chough/bugs/*.md merge=chough-bug",
        "knowledge/index.md merge=chough-generated",
        "knowledge/journal/feed.xml merge=chough-generated",
    ] {
        assert!(
            attributes.lines().any(|declared| declared == line),
            "{line} missing: {attributes:?} {out:#}"
        );
    }
    assert_eq!(
        git_config(&fixture, "merge.chough-bug.driver"),
        "chough bug merge %O %A %B"
    );
    assert_eq!(
        git_config(&fixture, "merge.chough-generated.driver"),
        "chough library merge %O %A %B"
    );
    fixture.commit("base");
    let add = |title: &str| {
        fixture.ok(&[
            "journal",
            "add",
            "--kind",
            "learned",
            "--title",
            title,
            "--body",
            "One line.",
        ])["post"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    fixture.git(&["checkout", "-b", "theirs"]);
    let theirs = add("Their SYNTHETIC post");
    fixture.commit("their post");
    fixture.git(&["checkout", "main"]);
    let ours = add("Our SYNTHETIC post");
    fixture.commit("our post");
    assert!(
        git_with_chough(&fixture, &["merge", "--no-edit", "theirs"]),
        "the merge conflicted"
    );
    let feed = "knowledge/journal/feed.xml";
    well_formed(&fixture.read(feed)).unwrap_or_else(|error| panic!("{error}"));
    fixture.ok(&["library", "index"]);
    fixture.ok(&["library", "index", "--check"]);
    let rebuilt = fixture.read(feed);
    for post in [&ours, &theirs] {
        let name = post
            .trim_start_matches("knowledge/journal/")
            .trim_end_matches(".md");
        assert!(
            rebuilt.contains(&format!("urn:chough:journal:{name}<")),
            "{rebuilt}"
        );
    }
}

/// REQ-cli-047: `chough init` appends only the merge lines a `.gitattributes` lacks, after
/// its last line, changing no line; it honours `library-dir`, and a driver the clone already
/// sets is kept.
#[test]
fn init_appends_only_the_missing_merge_lines_and_keeps_a_set_driver() {
    let fixture = Fixture::new();
    fixture.git(&["init"]);
    let existing = "* text=auto\n.chough/bugs/*.md   merge=chough-bug";
    fixture.write(".gitattributes", existing);
    fixture.git(&[
        "config",
        "--local",
        "merge.chough-bug.driver",
        "SYNTHETIC-own-driver %O %A %B",
    ]);
    fixture.ok(&[
        "pref",
        "set",
        "library-dir",
        "notes",
        "--source",
        "SYNTHETIC: call it notes",
    ]);
    fixture.ok(&[
        "init",
        "--objective",
        "Ship a focused change",
        "--module",
        "cli",
    ]);
    assert_eq!(
        fixture.read(".gitattributes"),
        format!(
            "{existing}\nnotes/index.md merge=chough-generated\nnotes/journal/feed.xml merge=chough-generated\n"
        )
    );
    assert_eq!(
        git_config(&fixture, "merge.chough-bug.driver"),
        "SYNTHETIC-own-driver %O %A %B"
    );
    assert_eq!(
        git_config(&fixture, "merge.chough-generated.driver"),
        "chough library merge %O %A %B"
    );
}

/// REQ-records-011, KNOW-33 (Q1, Leif's decision: posts are time-based): each new post
/// records `time`, the UTC time it was written to the second, and keeps its
/// `<date>-<slug>` name. The index's newest posts and the feed sort newest first by
/// time; a post without one sorts by date and then name after the timed posts of its
/// date, and the index marks it "(no time)". An entry's `<updated>` is its time, and
/// the same posts give identical bytes.
#[test]
fn posts_record_a_time_and_sort_newest_first_by_it() {
    let fixture = Fixture::new();
    fixture.init();
    let added = fixture.ok(&[
        "journal",
        "add",
        "--kind",
        "learned",
        "--title",
        "Written now",
        "--body",
        "One line.",
    ]);
    let name = added["post"].as_str().unwrap_or_default().to_string();
    let text = fixture.read(&name);
    let (front, _) = split(&text);
    let (date, time) = (field(front, "date"), field(front, "time"));
    let stem = name
        .trim_start_matches("knowledge/journal/")
        .trim_end_matches(".md")
        .to_string();
    assert!(stem.starts_with(&format!("{date}-")), "{text}");
    let shape = time.len() == 20
        && time.starts_with(&format!("{date}T"))
        && time.ends_with('Z')
        && [13, 16].iter().all(|at| time.as_bytes()[*at] == b':');
    assert!(
        shape,
        "time {time:?} is not UTC ISO 8601 to the second: {text}"
    );
    let post = |name: &str, date: &str, time: Option<&str>| {
        let time = time.map_or(String::new(), |time| format!("time: {time}\n"));
        fixture.write(
            &format!("knowledge/journal/{name}.md"),
            &format!(
                "---\nid: {name}\ntitle: SYNTHETIC {name}\ntype: journal\ndate: {date}\n{time}kind: learned\n---\n\n# SYNTHETIC {name}\n\nBody.\n"
            ),
        );
    };
    post(
        "2026-05-01-older",
        "2026-05-01",
        Some("2026-05-01T23:00:00Z"),
    );
    post(
        "2026-05-02-a-early",
        "2026-05-02",
        Some("2026-05-02T08:00:00Z"),
    );
    post("2026-05-02-m-untimed", "2026-05-02", None);
    post("2026-05-02-b-untimed", "2026-05-02", None);
    post(
        "2026-05-02-z-late",
        "2026-05-02",
        Some("2026-05-02T20:00:00Z"),
    );
    post("2026-05-03-next-day", "2026-05-03", None);
    fixture.ok(&["library", "index"]);
    let order = [
        stem.as_str(),
        "2026-05-03-next-day",
        "2026-05-02-z-late",
        "2026-05-02-a-early",
        "2026-05-02-b-untimed",
        "2026-05-02-m-untimed",
        "2026-05-01-older",
    ];
    let index = fixture.read("knowledge/index.md");
    let listed: Vec<&str> = index
        .lines()
        .filter(|line| line.starts_with("- ["))
        .filter_map(|line| line.split("](journal/").nth(1)?.split(".md)").next())
        .collect();
    assert_eq!(listed, order, "{index}");
    for (name, untimed) in [
        ("2026-05-03-next-day", true),
        ("2026-05-02-b-untimed", true),
        ("2026-05-02-z-late", false),
        (stem.as_str(), false),
    ] {
        let line = index
            .lines()
            .find(|line| line.contains(&format!("](journal/{name}.md)")))
            .unwrap_or_default();
        assert_eq!(line.ends_with(" (no time)"), untimed, "{line}");
    }
    let feed = fixture.read("knowledge/journal/feed.xml");
    let entries: Vec<&str> = feed
        .split("<id>urn:chough:journal:")
        .skip(1)
        .filter_map(|rest| rest.split('<').next())
        .collect();
    assert_eq!(entries, order, "{feed}");
    for (name, updated) in [
        ("2026-05-02-z-late", "2026-05-02T20:00:00Z"),
        ("2026-05-02-b-untimed", "2026-05-02T00:00:00Z"),
        (stem.as_str(), time.as_str()),
    ] {
        let entry = feed
            .split(&format!("<id>urn:chough:journal:{name}</id>"))
            .nth(1)
            .and_then(|rest| rest.split("<updated>").nth(1))
            .and_then(|rest| rest.split('<').next());
        assert_eq!(entry, Some(updated), "{name}: {feed}");
    }
    assert_eq!(
        feed.split("<updated>")
            .nth(1)
            .and_then(|rest| rest.split('<').next()),
        Some(time.as_str()),
        "the feed's updated is the newest entry's time: {feed}"
    );
    fixture.ok(&["library", "index", "--check"]);
    let first = (fixture.read("knowledge/index.md"), feed.clone());
    fixture.ok(&["library", "index"]);
    assert_eq!(
        (
            fixture.read("knowledge/index.md"),
            fixture.read("knowledge/journal/feed.xml")
        ),
        first
    );
}

/// REQ-cli-044 (BUG-a-journal-post-s-own-heading-writes-its-title-raw-so-a-title-can-add-a-463f7e7f0cc3606e22de1fa0):
/// a post's own `# ` heading holds its title as inert Markdown, as the index line does,
/// so a title can add neither a link nor HTML to the post. `journal add` and the closed
/// post are checked; the shipped post at done is written by the same writer.
#[test]
fn a_posts_heading_holds_its_title_as_inert_markdown() {
    let title = "SYNTHETIC <b> [x](y) `code` \\ end";
    let heading = "# SYNTHETIC \\<b\\> \\[x\\](y) \\`code\\` \\\\ end";
    let fixture = Fixture::new();
    fixture.ok(&["init", "--objective", title, "--module", "cli"]);
    let added = fixture.ok(&[
        "journal",
        "add",
        "--kind",
        "learned",
        "--title",
        title,
        "--body",
        "One line.",
    ]);
    let key = fixture.active_id();
    let closed = fixture.ok(&["session", "close", &key, "--reason", "SYNTHETIC reason"]);
    for post in [&added["post"], &closed["journal_post"]["post"]] {
        let text = fixture.read(post.as_str().unwrap_or_default());
        let (_, body) = split(&text);
        assert_eq!(
            body.lines().find(|line| line.starts_with("# ")),
            Some(heading),
            "{text}"
        );
    }
    // The librarian refreshes the vault at release, not here, so the release task
    // rebuilds before the check passes.
    fixture.ok(&["library", "index"]);
    fixture.ok(&["library", "index", "--check"]);
}

/// REQ-cli-044, KNOW-14 (BUG-journal-add-link-refuses-a-tracked-path-written-with-or-a-fragment-sayi-c42412d03e5dfd12e4d28a9a):
/// a tracked path is accepted however a person writes it relatively: a leading `./` is
/// dropped, and a `#fragment` is kept on the stored link while the path before it is
/// checked. A tracked folder stays accepted; an untracked path with a fragment, a bare
/// fragment and a bare `./` are refused with nothing written.
#[test]
fn journal_links_take_a_dot_slash_path_and_keep_a_fragment() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.commit("init");
    fixture.write("SYNTHETIC-untracked.md", "never committed\n");
    let add = |link: &str| {
        let args = [
            "journal", "add", "--kind", "learned", "--title", link, "--body", "x", "--link", link,
        ];
        fixture.run(&args)
    };
    for (link, stored) in [
        ("./specs/cli/requirements.md", "specs/cli/requirements.md"),
        (
            "specs/cli/requirements.md#req-cli-044",
            "specs/cli/requirements.md#req-cli-044",
        ),
        (
            "./specs/cli/requirements.md#req-cli-044",
            "specs/cli/requirements.md#req-cli-044",
        ),
        ("./specs/", "specs/"),
    ] {
        let output = add(link);
        assert!(
            output.status.success(),
            "{link}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let added: Value = serde_json::from_slice(&output.stdout).unwrap();
        let text = fixture.read(added["post"].as_str().unwrap_or_default());
        let (front, body) = split(&text);
        assert_eq!(items(front, "links"), vec![stored.to_string()], "{text}");
        assert!(
            body.contains(&format!("Read more: [{stored}](../../{stored})\n")),
            "{text}"
        );
    }
    fixture.ok(&["library", "index", "--check"]);
    let before = tree(&fixture, "knowledge");
    for link in ["./SYNTHETIC-untracked.md#x", "#only-a-fragment", "./"] {
        let output = add(link);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{link} was accepted");
        assert!(
            error.contains("neither an http(s) URL nor a project path Git tracks"),
            "{link}: {error}"
        );
        assert_eq!(
            tree(&fixture, "knowledge"),
            before,
            "{link} wrote something"
        );
    }
}

/// REQ-records-011, TC-records-journal-post-uses-the-title-and-summary: the agent sets the
/// post's short title and summary with `chough checkpoint --title` and `--summary` before
/// the move into done; the post uses them, one paragraph per summary line, and the story
/// keeps both. A title over 72 bytes or holding a line break, and a summary over 900
/// bytes, are refused with nothing written, and an empty value removes the field.
#[test]
fn the_post_uses_the_title_and_summary_the_agent_set() {
    let fixture = at_accept();
    let file = fixture.session_file();
    let before = fixture.read(&file);
    let long_title = "t".repeat(73);
    let long_summary = "s".repeat(901);
    for (args, why) in [
        (vec!["checkpoint", "--title", long_title.as_str()], "72"),
        (vec!["checkpoint", "--title", "two\nlines"], "U+000A"),
        (
            vec!["checkpoint", "--summary", long_summary.as_str()],
            "900",
        ),
    ] {
        let refused = fixture.fails(&args);
        assert!(refused.contains(why), "{args:?}: {refused}");
        assert_eq!(fixture.read(&file), before, "{args:?} wrote");
    }
    let title = "Chough 0.6.0: human-first records";
    let lines = [
        "Records became one Markdown file each, because people read them first.",
        "The full suite passed: 641 tests on the final commit.",
        "Next: the tag, once Leif says go.",
    ];
    fixture.ok(&["checkpoint", "--title", "A first try"]);
    fixture.ok(&["checkpoint", "--title", ""]);
    let current = fixture.read(&file);
    let (front, _) = split(&current);
    assert_eq!(field(front, "title"), "", "an empty --title removes it");
    let summary = format!("{}\n\n{}\n{}\n", lines[0], lines[1], lines[2]);
    fixture.ok(&["checkpoint", "--title", title, "--summary", &summary]);
    let (_, text, story) = advance_to_done(&fixture);
    let (front, body) = split(&text);
    assert_eq!(field(front, "title"), title, "{text}");
    assert!(body.starts_with(&format!("# {title}\n\n")), "{body}");
    assert!(
        body.contains(&format!(
            "{}\n\n{}\n\n{}\n\nRead more:",
            lines[0], lines[1], lines[2]
        )),
        "{body}"
    );
    assert!(!body.contains("The SYNTHETIC change"), "{body}");
    let (story_front, _) = split(&story);
    assert_eq!(field(story_front, "title"), title, "{story}");
    assert_eq!(items(story_front, "summary"), lines, "{story}");
    // The librarian refreshes the vault at release, not here, so the release task
    // rebuilds before the check passes.
    fixture.ok(&["library", "index"]);
    fixture.ok(&["library", "index", "--check"]);
}

/// REQ-records-011, TC-records-journal-post-derives-a-title-and-body: without a title or
/// summary, the post's title is the objective's first clause and its body opens with the
/// current objective, not the Goal (#344), then holds
/// `Why:` with the first decision, `Verified:` with the newest verified entry and `Next:`
/// with the first open thread, cut at sentence ends within 1,200 bytes with its links.
#[test]
fn without_a_title_or_summary_the_post_derives_both_from_the_story() {
    let fixture = at_accept();
    fixture.ok(&[
        "checkpoint",
        "--objective",
        "Ship human-first records as one change, readable Markdown files and one story per session: dogfooded here",
        "--decision",
        "Records are Markdown, because people read them first",
        "--decision",
        "A later decision that is not the why",
        "--question",
        "Tag the release once Leif says go",
    ]);
    add_to_section(
        &fixture,
        "What was verified",
        "- The suite passed: 600 tests\n- The final run passed: 641 tests on the last commit",
    );
    let (_, text, _) = advance_to_done(&fixture);
    let (front, body) = split(&text);
    assert_eq!(
        field(front, "title"),
        "Ship human-first records as one change",
        "{text}"
    );
    assert!(body.len() <= 1_200, "{} bytes: {body}", body.len());
    assert_eq!(
        opening(body),
        "Ship human-first records as one change, readable Markdown files and one story per session: dogfooded here",
        "the body does not open with the objective: {body}"
    );
    assert!(!body.contains("The SYNTHETIC change"), "{body}");
    for part in [
        "Why: Records are Markdown, because people read them first",
        "Verified: The final run passed: 641 tests on the last commit",
        "Next: Tag the release once Leif says go",
    ] {
        assert!(body.contains(&format!("\n\n{part}")), "{part}: {body}");
    }
    assert!(!body.contains("A later decision"), "{body}");
    assert!(!body.contains("600 tests"), "{body}");
}

/// REQ-records-011, TC-records-journal-add-record-backfills-a-story: `chough journal add
/// --record <story>` writes the post of an archived story that has none, dated by the
/// story's `closed` with its latest Timeline time on that date, of kind `shipped` for a
/// done story, with the story's links and `record`; a second post for the same story, and
/// one for a story that does not exist, are refused with nothing written. A story whose
/// Timeline ends on another date than `closed` gets a post with no `time`.
#[test]
fn journal_add_record_backfills_an_archived_story() {
    let fixture = at_accept();
    let (post, _, story_text) = advance_to_done(&fixture);
    let (story_front, story_body) = split(&story_text);
    let id = field(story_front, "id");
    let story = format!(".chough/archive/sessions/{id}.md");
    let closed = field(story_front, "closed");
    let latest = story_body
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .filter_map(|line| line.get(..20))
        .filter(|time| time.len() == 20 && time.ends_with('Z') && time.as_bytes()[10] == b'T')
        .max()
        .expect("a timed Timeline entry")
        .to_string();
    assert!(latest.starts_with(&closed), "{latest} {closed}");
    std::fs::remove_file(fixture.root().join(&post)).unwrap();
    fixture.commit("the story, without its post");
    let missing = fixture.fails(&[
        "journal",
        "add",
        "--record",
        "2001-01-01-no-such-story",
        "--title",
        "T",
        "--body",
        "B",
    ]);
    assert!(missing.contains("2001-01-01-no-such-story"), "{missing}");
    let added = fixture.ok(&[
        "journal",
        "add",
        "--record",
        &id,
        "--title",
        "A focused change shipped",
        "--body",
        "It shipped, and its cases passed.",
    ]);
    let path = added["post"].as_str().unwrap_or_default().to_string();
    assert!(
        path.starts_with(&format!("knowledge/journal/{closed}-")),
        "{added:#}"
    );
    let text = fixture.read(&path);
    let (front, body) = split(&text);
    assert_eq!(field(front, "kind"), "shipped", "{text}");
    assert_eq!(field(front, "date"), closed, "{text}");
    assert_eq!(field(front, "time"), latest, "{text}");
    assert_eq!(field(front, "record"), story, "{text}");
    assert_eq!(field(front, "title"), "A focused change shipped", "{text}");
    assert_eq!(
        items(front, "links"),
        [PR.to_string(), story.clone(), format!("{ARCHIVE}/")],
        "{text}"
    );
    assert!(
        body.contains("It shipped, and its cases passed.\n\nRead more:"),
        "{body}"
    );
    let journal = tree(&fixture, "knowledge/journal");
    let again = fixture.fails(&[
        "journal", "add", "--record", &id, "--title", "Again", "--body", "Again.",
    ]);
    assert!(again.contains(&path), "{again}");
    assert_eq!(
        tree(&fixture, "knowledge/journal"),
        journal,
        "a refusal wrote"
    );
    // A story closed on a later date than its last Timeline entry: no time.
    std::fs::remove_file(fixture.root().join(&path)).unwrap();
    let edited = story_text.replace(&format!("closed: {closed}"), "closed: 2099-12-31");
    fixture.write(&story, &edited);
    fixture.commit("a story closed later");
    let added = fixture.ok(&[
        "journal",
        "add",
        "--record",
        &id,
        "--title",
        "Closed later",
        "--body",
        "Later.",
    ]);
    let text = fixture.read(added["post"].as_str().unwrap_or_default());
    let (front, _) = split(&text);
    assert_eq!(field(front, "date"), "2099-12-31", "{text}");
    assert_eq!(field(front, "time"), "", "{text}");
    fixture.ok(&["library", "index", "--check"]);
}

/// REQ-history-006, TC-history-story-receipts-in-time-order (t38j's fresh-eyes report): a
/// story's receipts are in observation-time order, oldest first, whatever order their
/// names sort in.
#[test]
fn a_storys_receipts_are_in_observation_time_order() {
    let fixture = at_accept();
    let add = |summary: &str| -> String {
        fixture.ok(&[
            "evidence",
            "add",
            "--criterion",
            "LIFE-1",
            "--requirement",
            "REQ-cli-001",
            "--contract",
            "specs/cli/cli.spec.md",
            "--kind",
            "human-observation",
            "--outcome",
            "passed",
            "--environment",
            "local",
            "--summary",
            summary,
        ])["observation"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let zeta = add("Zeta, the first run");
    std::thread::sleep(std::time::Duration::from_millis(1_100));
    let alpha = add("Alpha, the second run");
    assert!(
        alpha < zeta,
        "the names must sort against time: {alpha} {zeta}"
    );
    let (_, _, story) = advance_to_done(&fixture);
    let first = story
        .find(&format!("  - id: {zeta}"))
        .unwrap_or_else(|| panic!("no receipt for {zeta}: {story}"));
    let second = story
        .find(&format!("  - id: {alpha}"))
        .unwrap_or_else(|| panic!("no receipt for {alpha}: {story}"));
    assert!(
        first < second,
        "receipts are not in observation-time order: {story}"
    );
}

/// `chough journal add` as a child process the test can watch, with the fixture's
/// isolation: no actor variable and no identity file of this machine.
fn journal_add(fixture: &Fixture, title: &str) -> std::process::Command {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_chough"));
    command
        .arg("--root")
        .arg(fixture.root())
        .args(["journal", "add", "--kind", "learned", "--title", title])
        .args(["--body", "One short paragraph."])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    for name in common::ACTOR_VARIABLES {
        command.env_remove(name);
    }
    command.env("XDG_CONFIG_HOME", fixture.root().join(common::USER_CONFIG));
    command
}

/// REQ-cli-040 (#272), TC-cli-journal-add-holds-the-writer-lock: `journal add` is a
/// record writer, so while another process holds the project's writer lock it waits
/// and writes nothing, and once the lock is free it writes its post and the feed.
#[test]
fn journal_add_waits_for_the_writer_lock() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.commit("init");
    let lock_path = common::checkpoint_lock_path(fixture.root()).unwrap();
    std::fs::create_dir_all(lock_path.parent().unwrap()).unwrap();
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .unwrap();
    <std::fs::File as fs4::FileExt>::lock(&lock).unwrap();
    let posts = || -> Vec<String> {
        std::fs::read_dir(fixture.root().join("knowledge/journal"))
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .filter(|name| name.ends_with("a-synthetic-waiting-post.md"))
                    .collect()
            })
            .unwrap_or_default()
    };

    let mut add = journal_add(&fixture, "A SYNTHETIC waiting post")
        .spawn()
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(700));
    assert!(
        add.try_wait().unwrap().is_none(),
        "journal add did not wait for the writer lock"
    );
    assert_eq!(
        posts(),
        Vec::<String>::new(),
        "a post was written under another writer's lock"
    );

    <std::fs::File as fs4::FileExt>::unlock(&lock).unwrap();
    let output = add.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(posts().len(), 1);
    assert!(
        fixture
            .read("knowledge/journal/feed.xml")
            .contains("A SYNTHETIC waiting post")
    );
}

/// REQ-cli-040 (#272): twelve `journal add` commands at once each rebuild the feed from
/// the latest posts, so the last feed lists all twelve and the index check passes.
#[test]
fn parallel_journal_adds_all_reach_the_feed() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.commit("init");
    let adds: Vec<std::process::Child> = (1..=12)
        .map(|number| {
            journal_add(&fixture, &format!("SYNTHETIC storm post {number}"))
                .spawn()
                .unwrap()
        })
        .collect();
    for add in adds {
        let output = add.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let feed = fixture.read("knowledge/journal/feed.xml");
    assert_eq!(
        feed.matches("<title>SYNTHETIC storm post").count(),
        12,
        "{feed}"
    );
    fixture.ok(&["library", "index", "--check"]);
}

/// REQ-cli-040 (review of #302), TC-cli-journal-add-holds-the-writer-lock-with-no-
/// chough-directory: `journal add` writes in a project with no `.chough/` too, so it
/// takes the writer lock there as well, creating `.chough/local/` as any first writer
/// does, and a later add waits for a holder of that lock.
#[test]
fn journal_add_takes_the_writer_lock_in_a_project_with_no_chough_directory() {
    let fixture = Fixture::new();
    assert!(!fixture.exists(".chough"));
    let output = journal_add(&fixture, "A SYNTHETIC first post")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        fixture.exists(".chough/local/checkpoint.lock"),
        "journal add took no writer lock in a project with no .chough directory"
    );

    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(fixture.root().join(".chough/local/checkpoint.lock"))
        .unwrap();
    <std::fs::File as fs4::FileExt>::lock(&lock).unwrap();
    let mut add = journal_add(&fixture, "A SYNTHETIC second post")
        .spawn()
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(700));
    assert!(
        add.try_wait().unwrap().is_none(),
        "journal add did not wait for the writer lock"
    );
    <std::fs::File as fs4::FileExt>::unlock(&lock).unwrap();
    let output = add.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let feed = fixture.read("knowledge/journal/feed.xml");
    assert_eq!(feed.matches("<title>A SYNTHETIC ").count(), 2, "{feed}");
}

/// REQ-cli-040 (review of #302): in each of five projects with no `.chough/`, twelve
/// `journal add` commands at once leave a feed that lists all twelve. Without the lock
/// this fails only when the race is lost, so it is a timing-sensitive check.
#[test]
fn parallel_journal_adds_all_reach_the_feed_in_a_project_with_no_chough_directory() {
    for round in 1..=5 {
        let fixture = Fixture::new();
        let adds: Vec<std::process::Child> = (1..=12)
            .map(|number| {
                journal_add(&fixture, &format!("SYNTHETIC storm post {number}"))
                    .spawn()
                    .unwrap()
            })
            .collect();
        for add in adds {
            let output = add.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        let feed = fixture.read("knowledge/journal/feed.xml");
        assert_eq!(
            feed.matches("<title>SYNTHETIC storm post").count(),
            12,
            "round {round}: {feed}"
        );
        fixture.ok(&["library", "index", "--check"]);
    }
}

/// REQ-records-004, REQ-records-011 (#269), TC-records-the-journal-post-uses-the-filled-goal:
/// a session started without an objective holds the placeholder as its title and Goal;
/// after `checkpoint --objective` and the move into done, the journal post and the
/// archived story carry the objective, and neither keeps the placeholder.
#[test]
fn the_journal_post_and_story_use_the_objective_set_after_session_new() {
    const PLACEHOLDER: &str = "Describe the current objective before beginning work.";
    let fixture = at_accept();
    let file = fixture.session_file();
    let text = fixture.read(&file);
    let (head, rest) = text.split_once("## Goal\n").expect("a Goal section");
    let rest = rest
        .find("\n## ")
        .map_or(String::new(), |at| rest[at + 1..].to_string());
    let title_start = head.find("\n# ").expect("a title") + 1;
    let title_end = title_start + head[title_start..].find('\n').unwrap() + 1;
    let head = format!(
        "{}# {PLACEHOLDER}\n{}",
        &head[..title_start],
        &head[title_end..]
    );
    fixture.write(&file, &format!("{head}## Goal\n\n{PLACEHOLDER}\n\n{rest}"));
    fixture.set_front("objective", PLACEHOLDER);
    fixture.commit("a session started without an objective");
    fixture.ok(&[
        "checkpoint",
        "--objective",
        "Add a --shout option to greet.py that uppercases the greeting",
    ]);
    fixture.commit("the objective");
    let (_, post, story) = advance_to_done(&fixture);
    // One objective change: the Goal is the objective, so no closeout line (#344).
    assert!(!story.contains("Objective at closeout"), "{story}");
    for (name, text) in [("post", &post), ("story", &story)] {
        assert!(
            !text.contains(PLACEHOLDER),
            "the {name} keeps the placeholder:\n{text}"
        );
        assert!(
            text.contains("Add a --shout option to greet.py that uppercases the greeting"),
            "the {name} lacks the objective:\n{text}"
        );
    }
}

/// REQ-records-011, REQ-history-006 (#344 review), TC-records-a-changed-objective-is-in-the-post-and-one-story-line:
/// a session started without an objective has its placeholder filled by the first
/// `checkpoint --objective` and keeps that text when the objective changes again. At the
/// move into done, the post's body opens with the current objective, as its title does,
/// and the story keeps the first objective as its title and Goal and gains exactly one
/// line naming the objective at closeout.
#[test]
fn a_changed_objective_is_in_the_post_and_one_story_line() {
    const PLACEHOLDER: &str = "Describe the current objective before beginning work.";
    const FIRST: &str = "Ship the CSV export";
    const SECOND: &str = "Ship the JSON export instead";
    let fixture = at_accept();
    let file = fixture.session_file();
    let text = fixture.read(&file);
    let (head, rest) = text.split_once("## Goal\n").expect("a Goal section");
    let rest = rest
        .find("\n## ")
        .map_or(String::new(), |at| rest[at + 1..].to_string());
    let title_start = head.find("\n# ").expect("a title") + 1;
    let title_end = title_start + head[title_start..].find('\n').unwrap() + 1;
    let head = format!(
        "{}# {PLACEHOLDER}\n{}",
        &head[..title_start],
        &head[title_end..]
    );
    fixture.write(&file, &format!("{head}## Goal\n\n{PLACEHOLDER}\n\n{rest}"));
    fixture.set_front("objective", PLACEHOLDER);
    fixture.commit("a session started without an objective");
    fixture.ok(&["checkpoint", "--objective", FIRST]);
    fixture.ok(&["checkpoint", "--objective", SECOND]);
    fixture.commit("the objective, twice");
    let (_, post, story) = advance_to_done(&fixture);

    let (front, body) = split(&post);
    assert!(
        field(front, "title").starts_with("Ship the JSON export"),
        "{post}"
    );
    assert_eq!(
        opening(body),
        SECOND,
        "the post body does not open with the current objective:\n{post}"
    );
    assert!(
        !body.contains(FIRST),
        "the post keeps the first objective:\n{post}"
    );

    assert!(story.contains(&format!("\n# {FIRST}\n")), "{story}");
    assert!(story.contains(&format!("## Goal\n\n{FIRST}\n")), "{story}");
    assert_eq!(
        story
            .matches(&format!("Objective at closeout: {SECOND}"))
            .count(),
        1,
        "{story}"
    );
}

/// Text holding every control character a front matter value can hold raw: no tab, no
/// backslash and no quote.
const DIRTY: &str = "X\u{1b}[31m\u{7}\u{7f}\u{9b}31m\u{202e}\u{2066}Y";

/// The code points of the control characters `text` holds raw, a line feed aside
/// (REQ-records-016).
fn raw_controls(text: &str) -> Vec<String> {
    let mut held: Vec<String> = text
        .chars()
        .filter(|character| {
            *character != '\n'
                && matches!(
                    character,
                    '\u{0}'..='\u{1f}'
                        | '\u{7f}'..='\u{9f}'
                        | '\u{202a}'..='\u{202e}'
                        | '\u{2066}'..='\u{2069}'
                )
        })
        .map(|character| format!("U+{:04X}", character as u32))
        .collect();
    held.sort();
    held.dedup();
    held
}

/// REQ-cli-007 (#353), TC-cli-the-post-links-only-a-pull-request-form: a stored `pr` that
/// is neither a pull request number nor an `http(s)` URL, as an earlier release could
/// write, is left out of the journal post's links, and a session holding `pr: ""` links
/// none.
#[test]
fn a_stored_pr_that_is_neither_form_is_left_out_of_the_post() {
    for stored in [
        "\"src/pr.txt\"",
        "\"42](javascript:alert(1))\"",
        "\"https://x/1)[click](javascript:alert(1)\"",
        "\"\"",
    ] {
        let fixture = at_accept();
        fixture.set_front("pr", stored);
        fixture.commit("an odd pr");
        let (_, post, _) = advance_to_done(&fixture);
        assert!(
            !post.contains("the pull request")
                && !post.contains("javascript")
                && !post.contains("src/pr.txt"),
            "{stored}: {post}"
        );
    }
}

/// REQ-records-016, TC-records-generated-files-hold-text-as-printed: with a session and a
/// journal post from an earlier release holding each control character, the move into
/// done writes a story and a post holding none raw, and `chough library index` writes a
/// feed that parses as XML and an index holding none raw.
#[test]
fn generated_files_hold_stored_control_characters_as_printed() {
    let fixture = at_accept();
    fixture.set_front("objective", &format!("Ship {DIRTY} now"));
    fixture.set_front("title", &format!("Shipped {DIRTY} title"));
    fixture.write(
        "knowledge/journal/2026-05-01-older.md",
        &format!(
            "---\nid: 2026-05-01-older\ntitle: Older {DIRTY} post\ntype: journal\ntags: [chough/journal, chough/note]\ndate: 2026-05-01\nkind: note\n---\n# Older {DIRTY} post\n\nText {DIRTY} here.\n"
        ),
    );
    fixture.commit("records an earlier release wrote");
    let (post_path, post, story) = advance_to_done(&fixture);
    assert!(
        raw_controls(&post).is_empty(),
        "{post_path}: {:?}",
        raw_controls(&post)
    );
    assert!(
        raw_controls(&story).is_empty(),
        "story: {:?}",
        raw_controls(&story)
    );
    fixture.ok(&["library", "index"]);
    let feed = fixture.read("knowledge/journal/feed.xml");
    well_formed(&feed).unwrap_or_else(|problem| panic!("{problem}: {feed}"));
    assert!(
        raw_controls(&feed).is_empty(),
        "feed: {:?}",
        raw_controls(&feed)
    );
    let index = fixture.read("knowledge/index.md");
    assert!(
        raw_controls(&index).is_empty(),
        "index: {:?}",
        raw_controls(&index)
    );
}

/// Regression: closing or finishing a session whose objective is still the default
/// placeholder writes a journal post titled and named after the session slug rather than
/// `describe-the-current-objective-before-beginning-work`.
#[test]
fn placeholder_objective_falls_back_to_session_slug_on_close_and_done() {
    const PLACEHOLDER: &str = "Describe the current objective before beginning work.";

    // 1. `session close` with the default placeholder objective.
    let close_fixture = Fixture::new();
    close_fixture.init();
    close_fixture.ok(&["session", "new", "placeholder-close-slug"]);
    let key = close_fixture.active_id();
    let closed: Value =
        close_fixture.ok(&["session", "close", &key, "--reason", "SYNTHETIC reason"]);
    assert_eq!(closed["journal_post"]["status"], "written", "{closed:#}");
    let close_path = closed["journal_post"]["post"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        !close_path.contains("describe-the-current-objective-before-beginning-work"),
        "post path kept placeholder objective: {close_path}"
    );
    assert!(
        close_path.ends_with("-placeholder-close-slug.md"),
        "expected session slug in post path: {close_path}"
    );
    let close_text = close_fixture.read(&close_path);
    assert!(
        !close_text.contains(PLACEHOLDER),
        "close post body or title kept placeholder objective:\n{close_text}"
    );
    let (close_front, close_body) = split(&close_text);
    assert_eq!(
        field(close_front, "title"),
        "placeholder close slug",
        "{close_text}"
    );
    assert_eq!(
        opening(close_body),
        "placeholder close slug",
        "{close_text}"
    );

    // 2. `stage advance` (into `done`) with the default placeholder objective.
    let done_fixture = at_accept();
    done_fixture.set_front("objective", PLACEHOLDER);
    done_fixture.commit("placeholder objective at accept");
    let (done_path, done_text, _) = advance_to_done(&done_fixture);
    assert!(
        !done_path.contains("describe-the-current-objective-before-beginning-work"),
        "post path kept placeholder objective: {done_path}"
    );
    assert!(
        !done_text.contains(PLACEHOLDER),
        "done post body or title kept placeholder objective:\n{done_text}"
    );
    let (done_front, done_body) = split(&done_text);
    let done_title = field(done_front, "title");
    assert_ne!(
        done_title, "Describe the current objective before beginning work",
        "{done_text}"
    );
    assert!(
        !done_title.is_empty(),
        "post title should not be empty: {done_text}"
    );
    assert!(
        !opening(done_body).contains(PLACEHOLDER) && !opening(done_body).is_empty(),
        "done post opening should use derived slug title:\n{done_text}"
    );
}
