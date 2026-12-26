use super::Note;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Comparison {
    SameText,
    PossibleConflict {
        basis: Basis,
        line: usize,
        other_line: usize,
    },
    Unresolved,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    OppositeInstructions,
    DifferentValues,
}

#[derive(Ord, PartialOrd, Eq, PartialEq)]
enum Claim<'a> {
    Instruction(&'a str),
    Field(&'a str),
}

fn claims(document: &str) -> BTreeMap<Claim<'_>, Option<(usize, &str)>> {
    let mut claims = BTreeMap::new();
    for (at, line) in document.lines().enumerate() {
        let text = line.trim().trim_start_matches("- ").trim();
        let item = if let Some((word, rest)) = text.split_once(' ')
            && (word.eq_ignore_ascii_case("always") || word.eq_ignore_ascii_case("never"))
            && !rest.trim().is_empty()
        {
            (
                Claim::Instruction(rest.trim()),
                if word.eq_ignore_ascii_case("always") {
                    "always"
                } else {
                    "never"
                },
            )
        } else if let Some((label, value)) = text.split_once(": ")
            && !label.trim().is_empty()
            && !value.trim().is_empty()
        {
            (Claim::Field(label.trim()), value.trim())
        } else {
            continue;
        };
        claims
            .entry(item.0)
            .and_modify(|v| *v = None)
            .or_insert(Some((at + 1, item.1)));
    }
    claims
}

impl Note {
    pub fn same_text(&self, other: &str) -> bool {
        self.document.lines().eq(other.lines())
    }

    pub fn compare(&self, other: &str) -> Comparison {
        if self.same_text(other) {
            return Comparison::SameText;
        }
        let right = claims(other);
        for (key, value) in claims(&self.document) {
            if let Some((line, left)) = value
                && let Some(Some((other_line, right))) = right.get(&key)
                && left != *right
            {
                let basis = match key {
                    Claim::Instruction(_) => Basis::OppositeInstructions,
                    Claim::Field(_) => Basis::DifferentValues,
                };
                return Comparison::PossibleConflict {
                    basis,
                    line,
                    other_line: *other_line,
                };
            }
        }
        Comparison::Unresolved
    }
}
