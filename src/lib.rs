// SPDX-FileCopyrightText: 2027 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Compare explicit sets of capability revisions without choosing a revision for the caller.
//!
//! ```
//! use diapason::{Offers, Requirements, Outcome};
//!
//! let required = Requirements::new(&[("image.read", &[1, 3])])?;
//! let offered = Offers::new(&[("image.read", &[2, 3])])?;
//! let report = required.check(&offered);
//! assert!(report.is_satisfied());
//! assert_eq!(report.get("image.read"), Some(&Outcome::Common(vec![3])));
//! # Ok::<(), diapason::Invalid<'static>>(())
//! ```

#![no_std]

extern crate alloc;

mod declarations;
mod matching;

pub use declarations::{Invalid, Offers, Requirements};
pub use matching::{Outcome, Report};
