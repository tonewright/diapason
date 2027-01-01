// SPDX-FileCopyrightText: 2027 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use alloc::{collections::BTreeMap, vec::Vec};
use core::fmt;

pub(crate) type Entries<'a> = BTreeMap<&'a str, Vec<u32>>;

/// The capabilities a caller needs. Every entry is mandatory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Requirements<'a>(Entries<'a>);

/// The complete set of revisions a provider advertises for each capability.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offers<'a>(Entries<'a>);

/// A malformed declaration. Identifiers borrow the original input.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Invalid<'a> {
    /// An identifier is empty or contains whitespace or a control character.
    Identifier(&'a str),
    /// The same identifier appears in two entries.
    RepeatedIdentifier(&'a str),
    /// A declaration has no revisions.
    EmptyRevisions(&'a str),
    /// A revision occurs more than once for this identifier.
    RepeatedRevision(&'a str, u32),
}

impl fmt::Display for Invalid<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Identifier(id) => write!(out, "invalid identifier {id:?}"),
            Self::RepeatedIdentifier(id) => write!(out, "repeated identifier {id:?}"),
            Self::EmptyRevisions(id) => write!(out, "no revisions for {id:?}"),
            Self::RepeatedRevision(id, revision) => write!(out, "repeated revision {revision} for {id:?}"),
        }
    }
}

impl core::error::Error for Invalid<'_> {}

fn entries<'a>(rows: &[(&'a str, &[u32])]) -> Result<Entries<'a>, Invalid<'a>> {
    let mut entries = Entries::new();
    for &(id, revisions) in rows {
        if id.is_empty() || id.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(Invalid::Identifier(id));
        }
        let alloc::collections::btree_map::Entry::Vacant(slot) = entries.entry(id) else {
            return Err(Invalid::RepeatedIdentifier(id));
        };
        if revisions.is_empty() {
            return Err(Invalid::EmptyRevisions(id));
        }
        let mut sorted = revisions.to_vec();
        sorted.sort_unstable();
        if let Some(pair) = sorted.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(Invalid::RepeatedRevision(id, pair[0]));
        }
        slot.insert(sorted);
    }
    Ok(entries)
}

impl<'a> Requirements<'a> {
    /// Validate the required identifiers and accepted revisions. Returns the first invalid row.
    pub fn new(rows: &[(&'a str, &[u32])]) -> Result<Self, Invalid<'a>> {
        entries(rows).map(Self)
    }

    pub(crate) fn entries(&self) -> &Entries<'a> {
        &self.0
    }
}

impl<'a> Offers<'a> {
    /// Validate the offered identifiers and available revisions. Returns the first invalid row.
    pub fn new(rows: &[(&'a str, &[u32])]) -> Result<Self, Invalid<'a>> {
        entries(rows).map(Self)
    }

    pub(crate) fn revisions(&self, id: &str) -> Option<&[u32]> {
        self.0.get(id).map(Vec::as_slice)
    }
}
