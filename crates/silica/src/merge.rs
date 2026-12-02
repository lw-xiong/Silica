//! Three-way merge for "Merge entire file with...".
//!
//! Obsidian merges another note into the open one: it shows a plain diff of
//! the two files and the buttons that apply it. Silica does the same, and
//! where both sides changed the same line neighbours it leaves a conflict
//! block rather than guessing, which is the safe failure: nothing is
//! dropped and the note says exactly where a person has to choose.
//!
//! The diff is line-based with an LCS table over a common prefix and
//! suffix, so an unchanged note costs a line compare per line and two
//! unrelated files cost a table the size of both. Notes are taken as lines;
//! a file with CRLF endings keeps them, because a line here includes its
//! terminator.

/// What one hunk does to the base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Keep,
    Insert,
    Delete,
}

/// One run of the diff: `base` lines of the base note swapped for `theirs`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hunk {
    op: Op,
    /// The base lines this replaces; empty for an insertion.
    base: Vec<String>,
    /// The replacement lines; empty for a deletion.
    theirs: Vec<String>,
}

/// Merges `theirs` into `ours` against `base`: `ours` already carries the
/// changes somebody made, `theirs` is the note being merged in, and `base`
/// is the version they shared.
///
/// Returns the merged text and how many conflict blocks it holds.
pub fn merge(base: &str, ours: &str, theirs: &str) -> (String, usize) {
    let base: Vec<String> = lines(base);
    let ours: Vec<String> = lines(ours);
    let theirs: Vec<String> = lines(theirs);

    // * Everything the two sides already agree on is settled before either
    //   diff is taken, which is what keeps a big unchanged note from
    //   allocating a table at all.
    let prefix = common_prefix(&base, &ours).min(common_prefix(&base, &theirs));
    let suffix = common_suffix(&base[prefix..], &ours[prefix..])
        .min(common_suffix(&base[prefix..], &theirs[prefix..]));

    let base_mid = &base[prefix..base.len() - suffix];
    let ours_mid = &ours[prefix..ours.len() - suffix];
    let theirs_mid = &theirs[prefix..theirs.len() - suffix];

    let our_hunks = diff(base_mid, ours_mid);
    let their_hunks = diff(base_mid, theirs_mid);

    let mut out: Vec<String> = base[..prefix].to_vec();
    let mut conflicts = 0;
    conflicts += apply(&our_hunks, &their_hunks, &mut out);
    out.extend_from_slice(&base[base.len() - suffix..]);

    (out.concat(), conflicts)
}

/// A note's lines, each keeping its own terminator, plus a final line with
/// none when the note does not end in one.
fn lines(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split_inclusive('\n').map(str::to_string).collect()
}

fn common_prefix(a: &[String], b: &[String]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

fn common_suffix(a: &[String], b: &[String]) -> usize {
    a.iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count()
}

/// Line hunks turning `base` into `side`, in base order. Runs of equal
/// lines are folded into one `Keep`, so the caller sees the smallest set of
/// edits that explains the side.
fn diff(base: &[String], side: &[String]) -> Vec<Hunk> {
    let mut hunks = Vec::new();
    // * LCS table, built from the end so a hunk can be read forwards.
    let n = base.len();
    let m = side.len();
    let mut table = vec![0usize; (n + 1) * (m + 1)];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[i * (m + 1) + j] = if base[i] == side[j] {
                table[(i + 1) * (m + 1) + j + 1] + 1
            } else {
                table[(i + 1) * (m + 1) + j].max(table[i * (m + 1) + j + 1])
            };
        }
    }
    let mut i = 0;
    let mut j = 0;
    let mut kept: Vec<String> = Vec::new();
    let mut removed: Vec<String> = Vec::new();
    let mut added: Vec<String> = Vec::new();
    let flush = |hunks: &mut Vec<Hunk>, removed: &mut Vec<String>, added: &mut Vec<String>| {
        if removed.is_empty() && added.is_empty() {
            return;
        }
        let op = match (removed.is_empty(), added.is_empty()) {
            (true, _) => Op::Insert,
            (_, true) => Op::Delete,
            _ => Op::Delete,
        };
        hunks.push(Hunk {
            op,
            base: std::mem::take(removed),
            theirs: std::mem::take(added),
        });
    };
    // * A run of kept lines is its own hunk, emitted where the run sits: the
    // * caller walks the base with a cursor over both hunk lists, so a keep
    // * belongs between the edits that flank it — folding every kept line into
    // * one hunk at the front duplicates a line an edit also replaced and
    // * turns a clean merge into a conflict.
    let flush_keep = |hunks: &mut Vec<Hunk>, kept: &mut Vec<String>| {
        if !kept.is_empty() {
            hunks.push(Hunk {
                op: Op::Keep,
                base: std::mem::take(kept),
                theirs: Vec::new(),
            });
        }
    };
    while i < n && j < m {
        if base[i] == side[j] {
            flush(&mut hunks, &mut removed, &mut added);
            kept.push(base[i].clone());
            i += 1;
            j += 1;
        } else if table[(i + 1) * (m + 1) + j] >= table[i * (m + 1) + j + 1] {
            flush_keep(&mut hunks, &mut kept);
            removed.push(base[i].clone());
            i += 1;
        } else {
            flush_keep(&mut hunks, &mut kept);
            added.push(side[j].clone());
            j += 1;
        }
    }
    while i < n {
        flush_keep(&mut hunks, &mut kept);
        removed.push(base[i].clone());
        i += 1;
    }
    while j < m {
        flush_keep(&mut hunks, &mut kept);
        added.push(side[j].clone());
        j += 1;
    }
    flush(&mut hunks, &mut removed, &mut added);
    flush_keep(&mut hunks, &mut kept);
    hunks
}

/// One side's place in its hunk list: the hunk under the cursor and how many
/// of its base lines are already spent.
struct Cursor {
    ix: usize,
    used: usize,
}

impl Cursor {
    fn hunk<'a>(&self, side: &'a [Hunk]) -> Option<&'a Hunk> {
        side.get(self.ix)
    }

    /// Base lines the hunk under the cursor still covers.
    fn left(&self, side: &[Hunk]) -> usize {
        side.get(self.ix).map_or(0, |h| h.base.len() - self.used)
    }

    /// Spends `spent` base lines of this side's coverage: the first hunk may
    /// be spent in part (a keep is the only hunk that ever is), the rest
    /// whole. Lines already spent are never written again — the caller has
    /// either written them or replaced them.
    fn spend(&mut self, side: &[Hunk], mut spent: usize) {
        while spent > 0 {
            let Some(h) = side.get(self.ix) else { break };
            let left = h.base.len() - self.used;
            if left <= spent {
                spent -= left;
                self.ix += 1;
                self.used = 0;
            } else {
                self.used += spent;
                spent = 0;
            }
        }
    }
}

/// Applies both sides' hunks, appending to `out`. Returns the number of
/// conflict blocks written.
///
/// The two lists partition the same base but their boundaries do not have to
/// line up — what one side keeps whole the other may split with an edit — so
/// each side walks its own list by the base lines it still covers. Every line
/// is written from the hunk that owns it, never re-read from the base, so a
/// cursor that runs ahead of the other cannot copy the wrong lines.
fn apply(ours: &[Hunk], theirs: &[Hunk], out: &mut Vec<String>) -> usize {
    let mut conflicts = 0;
    let mut o = Cursor { ix: 0, used: 0 };
    let mut t = Cursor { ix: 0, used: 0 };
    loop {
        let oh = o.hunk(ours);
        let th = t.hunk(theirs);
        if oh.is_none() && th.is_none() {
            break;
        }
        // * An insertion covers no base line, so it goes where it sits. Two
        //   insertions at the same point are one answer when they match and
        //   a conflict when they do not — there is no base line to say
        //   which came first.
        if oh.is_some_and(|h| h.op == Op::Insert) && th.is_some_and(|h| h.op == Op::Insert) {
            if oh.unwrap().theirs == th.unwrap().theirs {
                out.extend(oh.unwrap().theirs.iter().cloned());
            } else {
                conflicts += 1;
                out.push("<<<<<<< ours\n".into());
                out.extend(oh.unwrap().theirs.iter().cloned());
                out.push("=======\n".into());
                out.extend(th.unwrap().theirs.iter().cloned());
                out.push(">>>>>>> theirs\n".into());
            }
            o.ix += 1;
            o.used = 0;
            t.ix += 1;
            t.used = 0;
            continue;
        }
        if oh.is_some_and(|h| h.op == Op::Insert) {
            out.extend(oh.unwrap().theirs.iter().cloned());
            o.ix += 1;
            o.used = 0;
            continue;
        }
        if th.is_some_and(|h| h.op == Op::Insert) {
            out.extend(th.unwrap().theirs.iter().cloned());
            t.ix += 1;
            t.used = 0;
            continue;
        }
        let o_left = o.left(ours);
        let t_left = t.left(theirs);
        let o_keep = oh.is_some_and(|h| h.op == Op::Keep);
        let t_keep = th.is_some_and(|h| h.op == Op::Keep);

        if o_keep && t_keep {
            // * Both keep the same run: step by the shorter side so the
            //   longer keep carries on against whatever follows it.
            let step = o_left.min(t_left);
            let run = &oh.unwrap().base[o.used..o.used + step];
            out.extend(run.iter().cloned());
            o.spend(ours, step);
            t.spend(theirs, step);
            continue;
        }
        if o_keep && !t_keep {
            if let Some(edit) = th {
                // * One side keeps where the other edits: the edit wins, and
                //   the kept lines inside the edit's span are gone with it.
                out.extend(edit.theirs.iter().cloned());
                t.ix += 1;
                t.used = 0;
                o.spend(ours, edit.base.len());
                continue;
            }
        }
        if !o_keep && t_keep {
            if let Some(edit) = oh {
                out.extend(edit.theirs.iter().cloned());
                o.ix += 1;
                o.used = 0;
                t.spend(theirs, edit.base.len());
                continue;
            }
        }

        match (oh, th) {
            // * Both sides changed base lines here.
            (Some(ho), Some(ht)) => {
                if ho.theirs == ht.theirs {
                    out.extend(ho.theirs.iter().cloned());
                } else {
                    conflicts += 1;
                    out.push("<<<<<<< ours\n".into());
                    out.extend(ho.theirs.iter().cloned());
                    out.push("=======\n".into());
                    out.extend(ht.theirs.iter().cloned());
                    out.push(">>>>>>> theirs\n".into());
                }
                let span = o_left.max(t_left);
                o.spend(ours, span);
                t.spend(theirs, span);
            }
            // * One side still has hunks; the other is spent.
            (Some(ho), None) => {
                if ho.op == Op::Keep {
                    out.extend(ho.base[o.used..].iter().cloned());
                } else {
                    out.extend(ho.theirs.iter().cloned());
                }
                o.spend(ours, o_left);
            }
            (None, Some(ht)) => {
                if ht.op == Op::Keep {
                    out.extend(ht.base[t.used..].iter().cloned());
                } else {
                    out.extend(ht.theirs.iter().cloned());
                }
                t.spend(theirs, t_left);
            }
            (None, None) => break,
        }
    }
    conflicts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unchanged_base_takes_the_other_side_whole() {
        let (out, conflicts) = merge("", "", "one\ntwo\n");
        assert_eq!(conflicts, 0);
        assert_eq!(out, "one\ntwo\n");
    }

    #[test]
    fn an_insertion_in_the_middle_lands_where_it_belongs() {
        let base = "a\nc\n";
        let theirs = "a\nb\nc\n";
        let (out, conflicts) = merge(base, base, theirs);
        assert_eq!(conflicts, 0);
        assert_eq!(out, "a\nb\nc\n");
    }

    #[test]
    fn both_sides_adding_the_same_line_is_not_a_conflict() {
        let base = "a\n";
        let side = "a\nb\n";
        let (out, conflicts) = merge(base, side, side);
        assert_eq!(conflicts, 0);
        assert_eq!(out, "a\nb\n");
    }

    #[test]
    fn both_sides_changing_the_same_line_conflicts_and_keeps_both() {
        let base = "a\nb\n";
        let (out, conflicts) = merge(base, "a\nmine\n", "a\nyours\n");
        assert_eq!(conflicts, 1);
        assert!(out.contains("<<<<<<< ours"), "{out}");
        assert!(out.contains("mine"), "{out}");
        assert!(out.contains("yours"), "{out}");
        assert!(out.contains(">>>>>>> theirs"), "{out}");
    }

    #[test]
    fn crlf_endings_survive() {
        let (out, _) = merge("a\r\nc\r\n", "a\r\nc\r\n", "a\r\nb\r\nc\r\n");
        assert_eq!(out, "a\r\nb\r\nc\r\n");
    }

    #[test]
    fn an_empty_base_merges_two_hand_added_notes() {
        let (out, conflicts) = merge("", "first\n", "second\n");
        assert_eq!(conflicts, 1, "two unrelated bodies have to be asked about");
        assert!(out.contains("first"));
        assert!(out.contains("second"));
    }

    /// Lines both sides keep stay where they are: a fold of every kept line
    /// into one hunk at the front duplicates a line an edit also replaced.
    #[test]
    fn kept_lines_stay_between_the_edits_that_flank_them() {
        // * ours replaces the middle line only; theirs replaces the last.
        let base = "a\nb\nc\n";
        let ours = "a\nB\nc\n";
        let theirs = "a\nb\nC\n";
        let (out, conflicts) = merge(base, ours, theirs);
        assert_eq!(conflicts, 0);
        assert_eq!(out, "a\nB\nC\n");
    }

    /// The audit's own case: three sides over one shared middle section.
    #[test]
    fn a_shared_middle_section_merges_from_all_three_sides() {
        let base = "a\nB\nc\ne\n";
        let ours = "a\nB\nc\ny\n";
        let theirs = "Z\nB\nc\ne\n";
        let (out, conflicts) = merge(base, ours, theirs);
        assert_eq!(conflicts, 0);
        assert_eq!(out, "Z\nB\nc\ny\n");
    }

    /// With only one side changed, the merge is that side's text exactly,
    /// whichever side carries the edit — the other side's keeps must not
    /// reorder or duplicate a line the edit already replaced.
    #[test]
    fn a_one_sided_merge_is_that_sides_text() {
        let cases = [
            ("a\nb\nc\nd\ne\n", "a\nB\nc\nd\nE\n"),
            ("a\nb\nc\n", "x\nb\nc\ny\n"),
            ("one\ntwo\n", "one\ntwo\nthree\nfour\n"),
            ("head\n\nmid\n\ntail\n", "head\n\nMID\n\ntail\n"),
            ("a\nB\nc\ne\n", "Z\nB\nc\ny\n"),
        ];
        for (base, edited) in cases {
            let (out, conflicts) = merge(base, base, edited);
            assert_eq!((out.as_str(), conflicts), (edited, 0), "theirs: {base:?}");
            let (out, conflicts) = merge(base, edited, base);
            assert_eq!((out.as_str(), conflicts), (edited, 0), "ours: {base:?}");
        }
    }
}
