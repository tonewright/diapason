// SPDX-FileCopyrightText: 2027 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Check declaration failures and the distinction between absent and unrequested entries.

use diapason::{Invalid, Offers, Outcome, Requirements};

#[test]
fn malformed_declarations_never_reach_matching() {
    fn reject(rows: &[(&str, &[u32])], why: Invalid<'_>) {
        assert_eq!(Requirements::new(rows).unwrap_err(), why);
        assert_eq!(Offers::new(rows).unwrap_err(), why);
    }
    for id in ["", " a", "a\tb", "x\u{a0}", "\0"] {
        reject(&[(id, &[1])], Invalid::Identifier(id));
    }
    reject(&[("a", &[])], Invalid::EmptyRevisions("a"));
    reject(&[("a", &[1]), ("a", &[2])], Invalid::RepeatedIdentifier("a"));
    reject(&[("a", &[7, 3, 7, 3])], Invalid::RepeatedRevision("a", 3));
}

#[test]
fn a_report_outlives_the_providers_revision_lists() {
    let name = String::from("Δ");
    let result = {
        let required = Requirements::new(&[(&name, &[1]), ("Z", &[2])]).unwrap();
        let offered = Offers::new(&[("Δ", &[1]), ("z", &[3])]).unwrap();
        required.check(&offered)
    };
    assert_eq!(result.get("z"), None);
    assert_eq!(result.get("Z"), Some(&Outcome::Missing));
    assert_eq!(result.get("Δ"), Some(&Outcome::Common(vec![1])));
}

#[test]
fn every_pair_of_small_nonempty_sets_agrees_with_membership() {
    let revisions = |bits: u32| (0..6).filter(|r| bits & (1u32 << r) != 0u32).collect::<Vec<u32>>();
    for left in 1..64 {
        let required = Requirements::new(&[("a", &revisions(left))]).unwrap();
        for right in 1..64 {
            let offered = Offers::new(&[("a", &revisions(right))]).unwrap();
            let result = required.check(&offered);
            let expected = if left & right == 0 { Outcome::Disjoint } else { Outcome::Common(revisions(left & right)) };
            assert_eq!(result.get("a"), Some(&expected), "{left} {right}");
        }
    }
}
