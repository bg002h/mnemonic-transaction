//! `mt`'s argv classifier (`SPEC_mt_v0_1.md` §8.2f), exported unchanged.
//!
//! [`argv_carrier`] takes a RAW argv token and does its own normalisation:
//! the value of a `--flag=value` token ([`split_flag_value`]), every Unicode
//! whitespace character and `-` removed, then the PSBT stem, the `mt1`
//! prefix (or `mtl`/`mti`) with 37 or more bech32 symbols, an elided chunk
//! (37 or more bech32 symbols, not all hex), or 100 or more even-length hex.
//! A caller puts nothing in front of it, so it refuses what `mt` refuses.
//!
//! [`admitted_form`] is what `--allow-argv-secret` hands the verb for an
//! admitted token: `mt`'s `argv_intake` admits `admitted_form(carrier,
//! split_flag_value(token).1)` and keeps the flag of a `--flag=value` token.

pub use crate::validate::{Carrier, admitted_form, argv_carrier, split_flag_value};
