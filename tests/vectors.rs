// SPDX-FileCopyrightText: 2027 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Exercise the public API from the portable conformance cases.

use diapason::{Offers, Outcome, Requirements};

fn rows(input: &str) -> Vec<(&str, Vec<u32>)> {
    if input == "-" {
        return Vec::new();
    }
    input.split(' ').map(|entry| {
        let (key, numbers) = entry.rsplit_once('=').unwrap();
        (key, numbers.split(',').map(|n| n.parse().unwrap()).collect())
    }).collect()
}

fn borrowed<'a>(rows: &'a [(&'a str, Vec<u32>)]) -> Vec<(&'a str, &'a [u32])> {
    rows.iter().map(|(key, values)| (*key, values.as_slice())).collect()
}

#[test]
fn every_vector_reports_all_required_entries_in_order() {
    let mut cases = include_str!("../cases/revisions.tsv").lines();
    assert_eq!(cases.next(), Some("name\trequired\toffered\toutcomes"));
    let mut names = std::collections::BTreeSet::new();
    for line in cases {
        let [name, required, offered, expected]: [&str; 4] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert!(names.insert(name), "{name}");
        let requirements = rows(required);
        let offers = rows(offered);
        let required = Requirements::new(&borrowed(&requirements)).unwrap();
        let offered = Offers::new(&borrowed(&offers)).unwrap();
        let result = required.check(&offered);
        let mut entries = Vec::new();
        for (id, outcome) in result.iter() {
            let value = match outcome {
                Outcome::Common(revisions) => revisions.iter().map(u32::to_string).collect::<Vec<_>>().join(","),
                Outcome::Missing => "missing".into(),
                Outcome::Disjoint => "disjoint".into(),
            };
            entries.push(format!("{id}={value}"));
        }
        let actual = if entries.is_empty() { "-".into() } else { entries.join(" ") };
        assert_eq!(actual, expected, "{name}");
        let unmet = expected.split(' ').any(|row| row.ends_with("=missing") || row.ends_with("=disjoint"));
        assert_eq!(result.is_satisfied(), !unmet, "{name}");
    }
    assert!(!names.is_empty());
}
