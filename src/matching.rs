// SPDX-FileCopyrightText: 2027 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use alloc::{collections::BTreeMap, vec::Vec};
use core::cmp::Ordering;

use crate::{Offers, Requirements};

/// The evidence for one required capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// All shared revisions, in ascending order.
    Common(Vec<u32>),
    /// The provider made no offer for this identifier.
    Missing,
    /// The provider made an offer but no revision matched.
    Disjoint,
}

/// One outcome per requirement, borrowing only the required identifiers.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct Report<'a>(BTreeMap<&'a str, Outcome>);

impl<'a> Report<'a> {
    /// Whether every requirement has a common revision. An empty set of requirements succeeds.
    pub fn is_satisfied(&self) -> bool {
        self.0.values().all(|result| matches!(result, Outcome::Common(_)))
    }

    /// The outcome for a required identifier, or `None` if it was never requested.
    pub fn get(&self, id: &str) -> Option<&Outcome> {
        self.0.get(id)
    }

    /// All requirements and outcomes in identifier order, including unmet requirements.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&'a str, &Outcome)> {
        self.0.iter().map(|(&id, result)| (id, result))
    }
}

impl<'a> Requirements<'a> {
    /// Compare all requirements with explicit offers. Extra offers do not affect the result.
    pub fn check(&self, offers: &Offers<'_>) -> Report<'a> {
        Report(self.entries().iter().map(|(&id, required)| {
            let result = match offers.revisions(id) {
                Some(available) => intersection(required, available),
                None => Outcome::Missing,
            };
            (id, result)
        }).collect())
    }
}

fn intersection(mut left: &[u32], mut right: &[u32]) -> Outcome {
    let mut common = Vec::new();
    while let ([a, rest_a @ ..], [b, rest_b @ ..]) = (left, right) {
        match a.cmp(b) {
            Ordering::Less => left = rest_a,
            Ordering::Greater => right = rest_b,
            Ordering::Equal => {
                common.push(*a);
                left = rest_a;
                right = rest_b;
            }
        }
    }
    if common.is_empty() { Outcome::Disjoint } else { Outcome::Common(common) }
}
