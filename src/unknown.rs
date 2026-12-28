use std::error::Error;
use std::fmt;

use crate::{simple, ALIASES, CATALOG};

const LONGEST: usize = 40;
const SHOWN: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownIcon {
    name: String,
    close: Vec<&'static str>,
}

impl UnknownIcon {
    pub(crate) fn new(name: &str) -> UnknownIcon {
        let name: String = name.chars().take(LONGEST).collect();
        let close = closest(&simple(&name));
        UnknownIcon { name, close }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn suggestions(&self) -> &[&'static str] {
        &self.close
    }
}

impl fmt::Display for UnknownIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "there is no icon named {:?}. ", self.name)?;
        match self.close.as_slice() {
            [] => f.write_str("Search every icon at https://otttter.com/package/otttter-icon"),
            [only] => write!(f, "Did you mean {only:?}?"),
            [first @ .., last] => {
                f.write_str("Did you mean ")?;
                for name in first {
                    write!(f, "{name:?}, ")?;
                }
                write!(f, "or {last:?}?")
            }
        }
    }
}

impl Error for UnknownIcon {}

fn closest(wanted: &str) -> Vec<&'static str> {
    if wanted.is_empty() {
        return Vec::new();
    }
    let limit = (wanted.len() / 3).max(1);
    let spelled = CATALOG.iter().map(|(name, _, _)| (*name, *name)).chain(ALIASES.iter().copied()).filter_map(|(written, name)| {
        let steps = distance(&simple(written), wanted);
        (steps <= limit).then_some((steps, name))
    });
    let meant = CATALOG.iter().filter(|(_, _, words)| words.split(' ').any(|word| simple(word) == wanted)).map(|(name, _, _)| (limit + 1, *name));
    let mut found: Vec<(usize, &'static str)> = spelled.chain(meant).collect();
    found.sort_by_key(|(steps, name)| (*steps, name.len(), *name));
    let mut names = Vec::new();
    for (_, name) in found {
        if !names.contains(&name) {
            names.push(name);
        }
        if names.len() == SHOWN {
            break;
        }
    }
    names
}

fn distance(left: &str, right: &str) -> usize {
    let mut row: Vec<usize> = (0..=right.len()).collect();
    for (down, a) in left.bytes().enumerate() {
        let mut corner = row[0];
        row[0] = down + 1;
        for (across, b) in right.bytes().enumerate() {
            let above = row[across + 1];
            row[across + 1] = (corner + usize::from(a != b)).min(above + 1).min(row[across] + 1);
            corner = above;
        }
    }
    row[right.len()]
}
