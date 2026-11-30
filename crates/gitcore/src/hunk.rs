use crate::exec::CommandError;
use crate::runner::RepoLocation;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchSide {
    Old,
    New,
}

struct Hunk<'a> {
    old: Range<usize>,
    new: Range<usize>,
    text: &'a str,
}

fn range_of(spec: &str, sign: char) -> Option<Range<usize>> {
    let spec = spec.strip_prefix(sign)?;
    let (start, count) = match spec.split_once(',') {
        Some((start, count)) => (start.parse().ok()?, count.parse().ok()?),
        None => (spec.parse().ok()?, 1),
    };
    Some(start..start + count)
}

fn parse_header(line: &str) -> Option<(Range<usize>, Range<usize>)> {
    let mut parts = line.strip_prefix("@@ ")?.split(' ');
    Some((range_of(parts.next()?, '-')?, range_of(parts.next()?, '+')?))
}

fn split(patch: &str) -> (&str, Vec<Hunk<'_>>) {
    let mut starts = Vec::new();
    let mut offset = 0;
    for line in patch.split_inclusive('\n') {
        if let Some((old, new)) = parse_header(line) {
            starts.push((offset, old, new));
        }
        offset += line.len();
    }
    let header_end = starts.first().map_or(patch.len(), |(start, _, _)| *start);
    let ends = starts.iter().skip(1).map(|(start, _, _)| *start).chain([patch.len()]);
    let hunks = starts
        .iter()
        .zip(ends)
        .map(|((start, old, new), end)| Hunk {
            old: old.clone(),
            new: new.clone(),
            text: &patch[*start..end],
        })
        .collect();
    (&patch[..header_end], hunks)
}

pub fn hunk_at(patch: &str, side: PatchSide, line: usize) -> Option<usize> {
    split(patch).1.iter().position(|hunk| match side {
        PatchSide::Old => hunk.old.contains(&line),
        PatchSide::New => hunk.new.contains(&line),
    })
}

fn without_mode_lines(header: &str) -> String {
    header
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("old mode ") && !line.starts_with("new mode "))
        .collect()
}

pub fn hunk_patch(patch: &str, index: usize) -> Option<String> {
    let (header, hunks) = split(patch);
    let hunk = hunks.get(index)?;
    Some(format!("{}{}", without_mode_lines(header), hunk.text))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineSpan {
    pub start_side: PatchSide,
    pub start: usize,
    pub end_side: PatchSide,
    pub end: usize,
}

struct BodyLine<'a> {
    text: &'a str,
    old: Option<usize>,
    new: Option<usize>,
}

impl BodyLine<'_> {
    fn kind(&self) -> char {
        self.text.chars().next().unwrap_or(' ')
    }

    fn number(&self, side: PatchSide) -> Option<usize> {
        match side {
            PatchSide::Old => self.old,
            PatchSide::New => self.new,
        }
    }
}

fn body_lines<'a>(hunk: &Hunk<'a>) -> Vec<BodyLine<'a>> {
    let (mut old, mut new) = (hunk.old.start, hunk.new.start);
    hunk.text
        .split_inclusive('\n')
        .skip(1)
        .map(|text| {
            let mut line = BodyLine { text, old: None, new: None };
            match line.kind() {
                '-' => {
                    line.old = Some(old);
                    old += 1;
                }
                '+' => {
                    line.new = Some(new);
                    new += 1;
                }
                '\\' => {}
                _ => {
                    line.old = Some(old);
                    line.new = Some(new);
                    old += 1;
                    new += 1;
                }
            }
            line
        })
        .collect()
}

fn selected_lines(lines: &[&BodyLine], span: LineSpan) -> Option<Vec<bool>> {
    if span.start_side == span.end_side {
        let range = span.start.min(span.end)..=span.start.max(span.end);
        return Some(
            lines
                .iter()
                .map(|line| line.number(span.start_side).is_some_and(|number| range.contains(&number)))
                .collect(),
        );
    }
    let find = |side, number| lines.iter().position(|line| line.number(side) == Some(number));
    let (start, end) = (find(span.start_side, span.start)?, find(span.end_side, span.end)?);
    let range = start.min(end)..=start.max(end);
    Some((0..lines.len()).map(|index| range.contains(&index)).collect())
}

fn heading<'a>(hunk: &Hunk<'a>) -> &'a str {
    let header = hunk.text.split_inclusive('\n').next().unwrap_or_default();
    let rest = header.strip_prefix("@@ ").unwrap_or_default();
    rest.find(" @@").map_or("\n", |end| &rest[end + 3..])
}

struct CutHunk {
    body: String,
    old_count: usize,
    new_count: usize,
    changed: bool,
}

fn cut_hunk(lines: &[BodyLine], picks: &[bool]) -> CutHunk {
    let mut cut = CutHunk { body: String::new(), old_count: 0, new_count: 0, changed: false };
    let mut kept_previous = true;
    for (index, (line, &picked)) in lines.iter().zip(picks).enumerate() {
        match line.kind() {
            '\\' => {
                let after_removed = index > 0 && lines[index - 1].kind() == '-';
                let line_stays_after = lines[index + 1..]
                    .iter()
                    .zip(&picks[index + 1..])
                    .any(|(later, &later_picked)| later.kind() == '+' && !later_picked);
                if kept_previous && !(after_removed && line_stays_after) {
                    cut.body.push_str(line.text);
                }
                continue;
            }
            '-' if !picked => {
                kept_previous = false;
                continue;
            }
            '-' => {
                cut.body.push_str(line.text);
                cut.old_count += 1;
                cut.changed = true;
            }
            '+' if picked => {
                cut.body.push_str(line.text);
                cut.new_count += 1;
                cut.changed = true;
            }
            '+' => {
                cut.body.push(' ');
                cut.body.push_str(&line.text[1..]);
                cut.old_count += 1;
                cut.new_count += 1;
            }
            _ => {
                cut.body.push_str(line.text);
                cut.old_count += 1;
                cut.new_count += 1;
            }
        }
        kept_previous = true;
    }
    cut
}

pub fn lines_patch(patch: &str, span: LineSpan) -> Option<String> {
    let (header, hunks) = split(patch);
    let bodies: Vec<Vec<BodyLine>> = hunks.iter().map(body_lines).collect();
    let flat: Vec<&BodyLine> = bodies.iter().flatten().collect();
    let selected = selected_lines(&flat, span)?;
    let mut patch_text = without_mode_lines(header);
    let mut emitted = false;
    let mut offset = 0;
    let mut shift: isize = 0;
    for (hunk, lines) in hunks.iter().zip(&bodies) {
        let cut = cut_hunk(lines, &selected[offset..offset + lines.len()]);
        offset += lines.len();
        let new_offset = if hunk.new.is_empty() { hunk.new.start } else { hunk.new.start - 1 };
        let old_offset = new_offset.saturating_add_signed(shift);
        let old_start = if cut.old_count == 0 { old_offset } else { old_offset + 1 };
        shift += cut.old_count as isize - cut.new_count as isize;
        if cut.changed {
            emitted = true;
            patch_text.push_str(&format!(
                "@@ -{old_start},{} +{},{} @@{}",
                cut.old_count,
                hunk.new.start,
                cut.new_count,
                heading(hunk)
            ));
            patch_text.push_str(&cut.body);
        }
    }
    emitted.then_some(patch_text)
}

pub fn discard_patch(location: &RepoLocation, patch: &str) -> Result<(), CommandError> {
    let output = location.run_with_input(&["apply", "-R", "--whitespace=nowarn", "-"], patch.as_bytes())?;
    if output.success() {
        return Ok(());
    }
    Err(CommandError::Failed(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::{WorktreeDiff, worktree_file_patch};
    use crate::testutil::TempRepo;

    const TWO_HUNKS: &str = "\
diff --git a/a.txt b/a.txt
index 1111111..2222222 100644
--- a/a.txt
+++ b/a.txt
@@ -2,3 +2,3 @@
 two
-three
+THREE
 four
@@ -20,2 +20,3 @@
 twenty
+extra
 twentyone
";

    #[test]
    fn a_line_finds_the_hunk_that_holds_it_on_either_side() {
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::New, 3), Some(0));
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::Old, 3), Some(0));
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::New, 21), Some(1));
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::Old, 20), Some(1));
    }

    #[test]
    fn the_edges_of_a_hunk_belong_to_it_and_the_next_line_does_not() {
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::New, 2), Some(0));
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::New, 4), Some(0));
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::New, 5), None);
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::New, 1), None);
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::Old, 5), None);
    }

    #[test]
    fn a_line_between_two_hunks_finds_none() {
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::New, 10), None);
        assert_eq!(hunk_at(TWO_HUNKS, PatchSide::Old, 10), None);
    }

    #[test]
    fn a_hunk_with_a_zero_count_matches_only_on_its_non_empty_side() {
        let patch = "\
--- a/a.txt
+++ b/a.txt
@@ -5,2 +4,0 @@
-five
-six
";
        assert_eq!(hunk_at(patch, PatchSide::Old, 5), Some(0));
        assert_eq!(hunk_at(patch, PatchSide::Old, 6), Some(0));
        assert_eq!(hunk_at(patch, PatchSide::New, 4), None);

        let added = "\
--- a/a.txt
+++ b/a.txt
@@ -3,0 +4,2 @@
+x
+y
";
        assert_eq!(hunk_at(added, PatchSide::New, 4), Some(0));
        assert_eq!(hunk_at(added, PatchSide::New, 5), Some(0));
        assert_eq!(hunk_at(added, PatchSide::Old, 3), None);
    }

    #[test]
    fn a_header_without_a_count_means_one_line() {
        let patch = "\
--- a/a.txt
+++ b/a.txt
@@ -1 +1 @@
-old
+new
";
        assert_eq!(hunk_at(patch, PatchSide::Old, 1), Some(0));
        assert_eq!(hunk_at(patch, PatchSide::New, 1), Some(0));
        assert_eq!(hunk_at(patch, PatchSide::New, 2), None);
    }

    #[test]
    fn a_patch_with_no_hunk_finds_none() {
        let binary = "diff --git a/b.bin b/b.bin\nBinary files a/b.bin and b/b.bin differ\n";
        let mode = "diff --git a/a.sh b/a.sh\nold mode 100644\nnew mode 100755\n";
        for patch in [binary, mode, ""] {
            assert_eq!(hunk_at(patch, PatchSide::New, 1), None);
            assert_eq!(hunk_patch(patch, 0), None);
        }
    }

    #[test]
    fn a_hunk_patch_holds_the_file_header_and_only_that_hunk() {
        let first = hunk_patch(TWO_HUNKS, 0).unwrap();
        assert!(first.starts_with("diff --git a/a.txt b/a.txt\n"));
        assert!(first.contains("@@ -2,3 +2,3 @@\n two\n-three\n+THREE\n four\n"));
        assert!(!first.contains("twenty"));

        let second = hunk_patch(TWO_HUNKS, 1).unwrap();
        assert!(second.starts_with("diff --git a/a.txt b/a.txt\n"));
        assert!(second.ends_with("@@ -20,2 +20,3 @@\n twenty\n+extra\n twentyone\n"));
        assert!(!second.contains("THREE"));

        assert_eq!(hunk_patch(TWO_HUNKS, 2), None);
    }

    #[test]
    fn a_hunk_patch_drops_the_mode_change_of_the_file() {
        let patch = "\
diff --git a/a.sh b/a.sh
old mode 100644
new mode 100755
index 1111111..2222222
--- a/a.sh
+++ b/a.sh
@@ -1 +1 @@
-old
+new
";
        let single = hunk_patch(patch, 0).unwrap();

        assert!(!single.contains("mode"), "{single}");
        assert!(single.contains("--- a/a.sh\n+++ b/a.sh\n@@ -1 +1 @@\n-old\n+new\n"));
    }

    #[test]
    fn a_hunk_patch_keeps_the_mode_of_a_deleted_file() {
        let patch = "\
diff --git a/a.sh b/a.sh
deleted file mode 100644
index 1111111..0000000
--- a/a.sh
+++ /dev/null
@@ -1 +0,0 @@
-old
";
        assert_eq!(hunk_patch(patch, 0).unwrap(), patch);
    }

    #[test]
    fn a_hunk_patch_keeps_the_no_newline_marker() {
        let patch = "\
--- a/a.txt
+++ b/a.txt
@@ -1 +1 @@
-old
\\ No newline at end of file
+new
\\ No newline at end of file
";
        assert_eq!(hunk_patch(patch, 0).unwrap(), patch);
    }

    const THREE_ADDED: &str = "\
diff --git a/a.txt b/a.txt
index 1111111..2222222 100644
--- a/a.txt
+++ b/a.txt
@@ -1,2 +1,5 @@
 one
+x
+y
+z
 two
";

    const THREE_REMOVED: &str = "\
--- a/a.txt
+++ b/a.txt
@@ -1,4 +1,2 @@
 one
-two
-three
 four
";

    const REPLACED: &str = "\
--- a/a.txt
+++ b/a.txt
@@ -1,3 +1,3 @@
 a
-b
+B
 c
";

    fn span(start_side: PatchSide, start: usize, end_side: PatchSide, end: usize) -> LineSpan {
        LineSpan { start_side, start, end_side, end }
    }

    fn new_lines(start: usize, end: usize) -> LineSpan {
        span(PatchSide::New, start, PatchSide::New, end)
    }

    fn old_lines(start: usize, end: usize) -> LineSpan {
        span(PatchSide::Old, start, PatchSide::Old, end)
    }

    fn body_of(patch: &str) -> &str {
        &patch[patch.find("@@").unwrap()..]
    }

    #[test]
    fn one_added_line_of_three_is_kept_and_the_others_become_context() {
        let cut = lines_patch(THREE_ADDED, new_lines(3, 3)).unwrap();

        assert!(cut.starts_with("diff --git a/a.txt b/a.txt\n"));
        assert_eq!(body_of(&cut), "@@ -1,4 +1,5 @@\n one\n x\n+y\n z\n two\n");
    }

    #[test]
    fn one_removed_line_is_kept_and_the_other_removed_line_is_dropped() {
        let cut = lines_patch(THREE_REMOVED, old_lines(2, 2)).unwrap();

        assert_eq!(body_of(&cut), "@@ -1,3 +1,2 @@\n one\n-two\n four\n");
    }

    #[test]
    fn a_span_on_one_side_skips_the_lines_of_the_other_side() {
        let cut = lines_patch(REPLACED, new_lines(1, 3)).unwrap();

        assert_eq!(body_of(&cut), "@@ -1,2 +1,3 @@\n a\n+B\n c\n");
    }

    #[test]
    fn a_span_that_ends_on_the_other_side_takes_the_lines_between_in_patch_order() {
        let forward = lines_patch(REPLACED, span(PatchSide::Old, 2, PatchSide::New, 2)).unwrap();
        let backward = lines_patch(REPLACED, span(PatchSide::New, 2, PatchSide::Old, 2)).unwrap();

        assert_eq!(body_of(&forward), "@@ -1,3 +1,3 @@\n a\n-b\n+B\n c\n");
        assert_eq!(forward, backward);
    }

    #[test]
    fn a_span_may_run_backward_on_one_side() {
        let cut = lines_patch(THREE_ADDED, new_lines(3, 2)).unwrap();

        assert_eq!(body_of(&cut), "@@ -1,3 +1,5 @@\n one\n+x\n+y\n z\n two\n");
    }

    #[test]
    fn a_span_across_two_hunks_keeps_a_line_of_each_and_moves_the_old_start() {
        let cut = lines_patch(TWO_HUNKS, new_lines(3, 21)).unwrap();

        assert_eq!(
            body_of(&cut),
            "@@ -2,2 +2,3 @@\n two\n+THREE\n four\n@@ -19,2 +20,3 @@\n twenty\n+extra\n twentyone\n"
        );
    }

    #[test]
    fn a_hunk_with_no_selected_change_is_left_out_and_adds_no_shift() {
        let cut = lines_patch(TWO_HUNKS, new_lines(21, 21)).unwrap();

        assert_eq!(body_of(&cut), "@@ -20,2 +20,3 @@\n twenty\n+extra\n twentyone\n");
    }

    #[test]
    fn a_selection_of_context_lines_only_gives_nothing() {
        assert_eq!(lines_patch(TWO_HUNKS, new_lines(2, 2)), None);
        assert_eq!(lines_patch(TWO_HUNKS, old_lines(2, 2)), None);
    }

    #[test]
    fn a_span_that_matches_no_line_gives_nothing() {
        assert_eq!(lines_patch(TWO_HUNKS, new_lines(100, 100)), None);
        assert_eq!(lines_patch(TWO_HUNKS, span(PatchSide::Old, 3, PatchSide::New, 100)), None);
    }

    #[test]
    fn a_patch_with_no_hunk_gives_nothing() {
        let binary = "diff --git a/b.bin b/b.bin\nBinary files a/b.bin and b/b.bin differ\n";
        assert_eq!(lines_patch(binary, new_lines(1, 1)), None);
        assert_eq!(lines_patch("", new_lines(1, 1)), None);
    }

    #[test]
    fn a_zero_count_side_keeps_the_line_before_as_its_start() {
        let added = "--- a/a.txt\n+++ b/a.txt\n@@ -3,0 +4,2 @@\n+x\n+y\n";
        let cut = lines_patch(added, new_lines(5, 5)).unwrap();
        assert_eq!(body_of(&cut), "@@ -4,1 +4,2 @@\n x\n+y\n");

        let removed = "--- a/a.txt\n+++ b/a.txt\n@@ -5,2 +4,0 @@\n-five\n-six\n";
        let cut = lines_patch(removed, old_lines(6, 6)).unwrap();
        assert_eq!(body_of(&cut), "@@ -5,1 +4,0 @@\n-six\n");
    }

    #[test]
    fn the_text_after_the_header_stays() {
        let patch = "--- a/a.txt\n+++ b/a.txt\n@@ -2,3 +2,3 @@ fn main()\n two\n-three\n+THREE\n four\n";
        let cut = lines_patch(patch, old_lines(3, 3)).unwrap();

        assert_eq!(body_of(&cut), "@@ -2,4 +2,3 @@ fn main()\n two\n-three\n THREE\n four\n");
    }

    #[test]
    fn the_mode_lines_of_the_file_are_dropped() {
        let patch = "\
diff --git a/a.sh b/a.sh
old mode 100644
new mode 100755
index 1111111..2222222
--- a/a.sh
+++ b/a.sh
@@ -1 +1 @@
-old
+new
";
        let cut = lines_patch(patch, new_lines(1, 1)).unwrap();

        assert!(!cut.contains("mode"), "{cut}");
    }

    #[test]
    fn a_no_newline_marker_goes_with_its_dropped_line() {
        let patch = "\
--- a/a.txt
+++ b/a.txt
@@ -1,2 +1,3 @@
 a
-b
\\ No newline at end of file
+B
+c
";
        let cut = lines_patch(patch, new_lines(3, 3)).unwrap();

        assert_eq!(body_of(&cut), "@@ -1,2 +1,3 @@\n a\n B\n+c\n");
    }

    #[test]
    fn a_no_newline_marker_stays_with_a_kept_line() {
        let patch = "\
--- a/a.txt
+++ b/a.txt
@@ -1,2 +1,2 @@
 a
-b
\\ No newline at end of file
+B
";
        let cut = lines_patch(patch, span(PatchSide::Old, 2, PatchSide::New, 2)).unwrap();

        assert_eq!(body_of(&cut), "@@ -1,2 +1,2 @@\n a\n-b\n\\ No newline at end of file\n+B\n");
    }

    #[test]
    fn a_no_newline_marker_is_dropped_when_a_line_stays_after_a_kept_removed_line() {
        let patch = "\
--- a/a.txt
+++ b/a.txt
@@ -1,2 +1,2 @@
 a
-last
\\ No newline at end of file
+LAST
\\ No newline at end of file
";
        let cut = lines_patch(patch, old_lines(2, 2)).unwrap();

        assert_eq!(body_of(&cut), "@@ -1,3 +1,2 @@\n a\n-last\n LAST\n\\ No newline at end of file\n");
    }

    #[test]
    fn carriage_returns_stay_in_the_kept_lines() {
        let patch = "--- a/a.txt\n+++ b/a.txt\n@@ -1,2 +1,2 @@\n one\r\n-two\r\n+TWO\r\n";
        let cut = lines_patch(patch, span(PatchSide::Old, 2, PatchSide::New, 2)).unwrap();

        assert_eq!(body_of(&cut), "@@ -1,2 +1,2 @@\n one\r\n-two\r\n+TWO\r\n");
    }

    fn discard_nth(location: &RepoLocation, patch: &str, index: usize) -> Result<(), CommandError> {
        discard_patch(location, &hunk_patch(patch, index).unwrap())
    }

    fn numbered(count: usize) -> String {
        (1..=count).map(|n| format!("line{n}\n")).collect()
    }

    fn patch_of(repo: &TempRepo, path: &str) -> String {
        worktree_file_patch(&repo.location, WorktreeDiff::Unstaged, &[path]).unwrap()
    }

    fn read(repo: &TempRepo, path: &str) -> Vec<u8> {
        std::fs::read(repo.dir.path().join(path)).unwrap()
    }

    fn read_text(repo: &TempRepo, path: &str) -> String {
        String::from_utf8(read(repo, path)).unwrap().replace("\r\n", "\n")
    }

    fn two_changes(repo: &TempRepo, path: &str) -> String {
        repo.write(path, &numbered(30));
        repo.commit("first");
        let edited = numbered(30).replace("line3\n", "THREE\n").replace("line25\n", "TWENTYFIVE\n");
        repo.write(path, &edited);
        patch_of(repo, path)
    }

    #[test]
    fn discarding_a_hunk_reverses_only_that_hunk() {
        let repo = TempRepo::new();
        let patch = two_changes(&repo, "a.txt");
        assert_eq!(split(&patch).1.len(), 2);

        discard_nth(&repo.location, &patch, 0).unwrap();

        let text = read_text(&repo, "a.txt");
        assert!(text.contains("line3\n"));
        assert!(!text.contains("THREE"));
        assert!(text.contains("TWENTYFIVE\n"));
    }

    #[test]
    fn discarding_the_second_hunk_keeps_the_first() {
        let repo = TempRepo::new();
        let patch = two_changes(&repo, "a.txt");

        discard_nth(&repo.location, &patch, 1).unwrap();

        let text = read_text(&repo, "a.txt");
        assert!(text.contains("THREE\n"));
        assert!(text.contains("line25\n"));
        assert!(!text.contains("TWENTYFIVE"));
    }

    #[test]
    fn discarding_the_only_hunk_brings_back_the_index_content() {
        let repo = TempRepo::new();
        repo.write("a.txt", &numbered(10));
        repo.commit("first");
        repo.write("a.txt", &numbered(10).replace("line5\n", "FIVE\n"));
        let patch = patch_of(&repo, "a.txt");

        discard_nth(&repo.location, &patch, 0).unwrap();

        assert_eq!(patch_of(&repo, "a.txt"), "");
    }

    #[test]
    fn the_staged_part_stays_when_an_unstaged_hunk_is_discarded() {
        let repo = TempRepo::new();
        repo.write("a.txt", &numbered(30));
        repo.commit("first");
        repo.write("a.txt", &numbered(30).replace("line3\n", "THREE\n"));
        repo.git(&["add", "a.txt"]);
        let both = numbered(30).replace("line3\n", "THREE\n").replace("line25\n", "TWENTYFIVE\n");
        repo.write("a.txt", &both);
        let patch = patch_of(&repo, "a.txt");

        discard_nth(&repo.location, &patch, 0).unwrap();

        let text = read_text(&repo, "a.txt");
        assert!(text.contains("THREE\n"));
        assert!(text.contains("line25\n"));
        assert_eq!(repo.status().groups().staged.len(), 1);
        assert_eq!(patch_of(&repo, "a.txt"), "");
    }

    #[test]
    fn discarding_the_hunk_of_a_deleted_file_brings_the_file_back() {
        let repo = TempRepo::new();
        repo.write("gone.txt", &numbered(5));
        repo.commit("first");
        std::fs::remove_file(repo.dir.path().join("gone.txt")).unwrap();
        let patch = patch_of(&repo, "gone.txt");

        discard_nth(&repo.location, &patch, 0).unwrap();

        assert_eq!(patch_of(&repo, "gone.txt"), "");
        assert!(repo.dir.path().join("gone.txt").exists());
    }

    #[test]
    fn a_file_with_windows_line_endings_is_restored_byte_for_byte() {
        let repo = TempRepo::new();
        let original = numbered(30).replace('\n', "\r\n");
        repo.write("a.txt", &original);
        repo.commit("first");
        let edited = original.replace("line3\r\n", "THREE\r\n").replace("line25\r\n", "TWENTYFIVE\r\n");
        repo.write("a.txt", &edited);
        let patch = patch_of(&repo, "a.txt");

        discard_nth(&repo.location, &patch, 0).unwrap();

        let expected = original.replace("line25\r\n", "TWENTYFIVE\r\n");
        assert_eq!(String::from_utf8(read(&repo, "a.txt")).unwrap(), expected);
    }

    #[test]
    fn a_file_that_changed_after_the_patch_gives_a_git_error_and_no_change() {
        let repo = TempRepo::new();
        let patch = two_changes(&repo, "a.txt");
        let changed = numbered(30).replace("line3\n", "OTHER\n").replace("line25\n", "TWENTYFIVE\n");
        repo.write("a.txt", &changed);
        let before = read(&repo, "a.txt");

        let error = discard_nth(&repo.location, &patch, 0).unwrap_err();

        assert!(matches!(error, CommandError::Failed(_)), "{error:?}");
        assert_eq!(read(&repo, "a.txt"), before);
    }


    fn discard_lines(location: &RepoLocation, patch: &str, span: LineSpan) -> Result<(), CommandError> {
        discard_patch(location, &lines_patch(patch, span).unwrap())
    }

    #[test]
    fn discarding_one_added_line_keeps_the_other_added_lines() {
        let repo = TempRepo::new();
        repo.write("a.txt", &numbered(10));
        repo.commit("first");
        repo.write("a.txt", &numbered(10).replace("line5\n", "line5\nx\ny\nz\n"));
        let patch = patch_of(&repo, "a.txt");

        discard_lines(&repo.location, &patch, new_lines(7, 7)).unwrap();

        let text = read_text(&repo, "a.txt");
        assert_eq!(text, numbered(10).replace("line5\n", "line5\nx\nz\n"));
    }

    #[test]
    fn discarding_one_removed_line_brings_back_only_that_line() {
        let repo = TempRepo::new();
        repo.write("a.txt", &numbered(10));
        repo.commit("first");
        repo.write("a.txt", &numbered(10).replace("line4\nline5\n", ""));
        let patch = patch_of(&repo, "a.txt");

        discard_lines(&repo.location, &patch, old_lines(5, 5)).unwrap();

        let text = read_text(&repo, "a.txt");
        assert_eq!(text, numbered(10).replace("line4\n", ""));
    }

    #[test]
    fn a_span_across_two_hunks_reverses_the_lines_of_both() {
        let repo = TempRepo::new();
        let patch = two_changes(&repo, "a.txt");
        assert_eq!(split(&patch).1.len(), 2);

        discard_lines(&repo.location, &patch, span(PatchSide::Old, 3, PatchSide::New, 25)).unwrap();

        assert_eq!(read_text(&repo, "a.txt"), numbered(30));
        assert_eq!(patch_of(&repo, "a.txt"), "");
    }

    #[test]
    fn a_span_across_two_hunks_on_one_side_keeps_the_removed_lines_out() {
        let repo = TempRepo::new();
        let patch = two_changes(&repo, "a.txt");

        discard_lines(&repo.location, &patch, new_lines(3, 25)).unwrap();

        let text = read_text(&repo, "a.txt");
        assert_eq!(text, numbered(30).replace("line3\n", "").replace("line25\n", ""));
    }

    #[test]
    fn the_staged_part_stays_when_unstaged_lines_are_discarded() {
        let repo = TempRepo::new();
        repo.write("a.txt", &numbered(30));
        repo.commit("first");
        repo.write("a.txt", &numbered(30).replace("line3\n", "THREE\n"));
        repo.git(&["add", "a.txt"]);
        let both = numbered(30).replace("line3\n", "THREE\n").replace("line25\n", "line25\nx\ny\n");
        repo.write("a.txt", &both);
        let patch = patch_of(&repo, "a.txt");

        discard_lines(&repo.location, &patch, new_lines(26, 26)).unwrap();

        let text = read_text(&repo, "a.txt");
        assert_eq!(text, numbered(30).replace("line3\n", "THREE\n").replace("line25\n", "line25\ny\n"));
        assert_eq!(repo.status().groups().staged.len(), 1);
    }

    #[test]
    fn lines_of_a_file_with_windows_line_endings_keep_their_endings() {
        let repo = TempRepo::new();
        let original = numbered(10).replace('\n', "\r\n");
        repo.write("a.txt", &original);
        repo.commit("first");
        repo.write("a.txt", &original.replace("line5\r\n", "line5\r\nx\r\ny\r\n"));
        let patch = patch_of(&repo, "a.txt");

        discard_lines(&repo.location, &patch, new_lines(7, 7)).unwrap();

        let expected = original.replace("line5\r\n", "line5\r\nx\r\n");
        assert_eq!(String::from_utf8(read(&repo, "a.txt")).unwrap(), expected);
    }

    #[test]
    fn bringing_back_a_last_line_without_a_newline_keeps_the_lines_apart() {
        let repo = TempRepo::new();
        repo.write("a.txt", "a\nlast");
        repo.commit("first");
        repo.write("a.txt", "a\nLAST");
        let patch = patch_of(&repo, "a.txt");

        discard_lines(&repo.location, &patch, old_lines(2, 2)).unwrap();

        assert_eq!(read_text(&repo, "a.txt"), "a\nlast\nLAST");
    }

    #[test]
    fn lines_of_a_file_that_changed_after_the_patch_give_a_git_error_and_no_change() {
        let repo = TempRepo::new();
        repo.write("a.txt", &numbered(10));
        repo.commit("first");
        repo.write("a.txt", &numbered(10).replace("line5\n", "line5\nx\ny\n"));
        let patch = patch_of(&repo, "a.txt");
        repo.write("a.txt", &numbered(10).replace("line5\n", "line5\nOTHER\ny\n"));
        let before = read(&repo, "a.txt");

        let error = discard_lines(&repo.location, &patch, new_lines(7, 7)).unwrap_err();

        assert!(matches!(error, CommandError::Failed(_)), "{error:?}");
        assert_eq!(read(&repo, "a.txt"), before);
    }

    #[test]
    fn lines_of_a_path_with_spaces_and_non_ascii_characters_work() {
        let repo = TempRepo::new();
        repo.write("新 資料夾/檔 案.txt", &numbered(10));
        repo.commit("first");
        repo.write("新 資料夾/檔 案.txt", &numbered(10).replace("line5\n", "line5\nx\ny\n"));
        let patch = patch_of(&repo, "新 資料夾/檔 案.txt");

        discard_lines(&repo.location, &patch, new_lines(7, 7)).unwrap();

        let text = read_text(&repo, "新 資料夾/檔 案.txt");
        assert_eq!(text, numbered(10).replace("line5\n", "line5\nx\n"));
    }

    #[test]
    fn discards_a_hunk_in_a_wsl_repository() {
        let Some(scratch) = crate::testutil::WslScratch::create() else {
            return;
        };
        let location = RepoLocation::parse(&scratch.unc()).unwrap();
        location.run_checked(&["init", "-q", "-b", "main"]).unwrap();
        location.run_checked(&["config", "user.name", "Tester"]).unwrap();
        location.run_checked(&["config", "user.email", "t@example.com"]).unwrap();
        let file = std::path::Path::new(&scratch.unc()).join("a b.txt");
        std::fs::write(&file, numbered(30)).unwrap();
        location.run_checked(&["add", "a b.txt"]).unwrap();
        location.run_checked(&["commit", "-q", "-m", "first"]).unwrap();
        let edited = numbered(30).replace("line3\n", "THREE\n").replace("line25\n", "TWENTYFIVE\n");
        std::fs::write(&file, edited).unwrap();
        let patch = worktree_file_patch(&location, WorktreeDiff::Unstaged, &["a b.txt"]).unwrap();

        discard_nth(&location, &patch, 0).unwrap();

        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("line3\n"));
        assert!(text.contains("TWENTYFIVE\n"));
    }

    #[test]
    fn a_path_with_spaces_and_non_ascii_characters_works() {
        let repo = TempRepo::new();
        let patch = two_changes(&repo, "新 資料夾/檔 案.txt");

        discard_nth(&repo.location, &patch, 0).unwrap();

        let text = read_text(&repo, "新 資料夾/檔 案.txt");
        assert!(!text.contains("THREE"));
        assert!(text.contains("TWENTYFIVE"));
    }
}
