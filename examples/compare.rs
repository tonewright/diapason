// SPDX-FileCopyrightText: 2027 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Show each required capability, including missing and disjoint offers.

use diapason::{Offers, Outcome, Requirements};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let required = Requirements::new(&[
        ("image.read", &[1, 3]),
        ("image.crop", &[2]),
        ("image.save", &[1]),
    ])?;
    let offered = Offers::new(&[("image.read", &[2, 3]), ("image.crop", &[1, 3])])?;

    let report = required.check(&offered);
    for (id, outcome) in report.iter() {
        match outcome {
            Outcome::Common(revisions) => println!("{id} supports {revisions:?}"),
            Outcome::Disjoint => println!("{id} has no common revision"),
            Outcome::Missing => println!("{id} was not offered"),
        }
    }
    Ok(())
}
