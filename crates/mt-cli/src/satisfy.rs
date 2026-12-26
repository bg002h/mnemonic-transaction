//! Does an input satisfy the script it spends, if every signature in it is good?
//!
//! `mt` verifies no signature. This walks the script over the items the input holds
//! and takes every item shaped like a signature as a good one. So it can say one
//! thing for certain: with these items the script FAILS. That is what a tapscript
//! `multi_a` with a signature too few looks like, or an `and` of two keys with one
//! of them signed, or a public key hash with a signature and no public key.
//!
//! It never says that a transaction is good. A lock opcode passes here (the report
//! names the locks). An opcode this does not know, wherever it stands, ends the walk
//! without an answer: it may be one that succeeds.
//!
//! Where the spent output is known (a PSBT, a node), its hash is checked too; where
//! it is not, the input's own items say what it can be, or nothing is said.

use crate::validate::{SigCtx, sig_shape};
use bitcoin::hashes::{Hash, hash160, ripemd160, sha256, sha256d};
use bitcoin::script::Instruction;
use bitcoin::{Script, ScriptBuf, TxIn};

/// The output script of a pay-to-anchor output: `OP_1 <4e73>`. Its spend is empty
/// (Bitcoin Core `CScript::IsPayToAnchor`).
const PAY_TO_ANCHOR: [u8; 4] = [0x51, 0x02, 0x4e, 0x73];

/// Is this the script of a pay-to-anchor output, whose spend needs no signature?
pub fn is_pay_to_anchor(script: &Script) -> bool {
    script.as_bytes() == PAY_TO_ANCHOR
}

/// What the walk says of one input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The script succeeds if every signature that is there is good.
    Holds,
    /// It fails whatever the signatures are.
    Fails {
        /// It would succeed with a signature where an empty item stands for one.
        signatures_missing: bool,
    },
    /// `mt` cannot tell.
    Unknown,
}

const FAILS: Verdict = Verdict::Fails {
    signatures_missing: false,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rules {
    Legacy,
    V0,
    Tapscript,
}

/// Walk input `input`; `spent` is the script of the output it spends, if known.
pub fn verdict(input: &TxIn, spent: Option<&Script>) -> Verdict {
    let witness: Vec<Vec<u8>> = input.witness.to_vec();
    let pushed = pushes(&input.script_sig);
    match spent {
        Some(s) if is_pay_to_anchor(s) => Verdict::Holds,
        Some(s) if s.is_witness_program() => {
            if !input.script_sig.is_empty() {
                FAILS
            } else if s.is_p2tr() {
                taproot(witness)
            } else {
                version_0(s, witness)
            }
        }
        Some(s) if s.is_p2sh() => {
            let Some(mut items) = pushed else {
                return FAILS;
            };
            let Some(redeem) = items.pop() else {
                return FAILS;
            };
            if ScriptBuf::new_p2sh(&Script::from_bytes(&redeem).script_hash()).as_script() != s {
                return FAILS;
            }
            behind_a_script_hash(&redeem, items, witness)
        }
        Some(s) => match pushed {
            Some(items) if witness.is_empty() => walk(s, items, Rules::Legacy),
            Some(_) => FAILS,
            None => Verdict::Unknown,
        },
        None => by_the_items(input, pushed, witness),
    }
}

/// The spent output is not known: only what the items themselves settle.
fn by_the_items(input: &TxIn, pushed: Option<Vec<Vec<u8>>>, mut witness: Vec<Vec<u8>>) -> Verdict {
    if input.script_sig.is_empty() {
        if crate::validate::plain_tapscript_path(input) {
            return taproot(witness);
        }
        // One item: a key-path signature, or a witnessScript alone.
        if witness.len() < 2 || crate::validate::uncertain_script_path(input, None) {
            return Verdict::Unknown;
        }
        let last = witness.pop().unwrap_or_default();
        if witness.len() == 1 && last.len() == 33 && is_key(&last) {
            return walk(
                &key_hash_script(&last),
                vec![witness.remove(0), last],
                Rules::V0,
            );
        }
        return walk_a_script(&last, witness, Rules::V0);
    }
    let Some(mut items) = pushed else {
        return Verdict::Unknown;
    };
    let Some(last) = items.pop() else {
        return Verdict::Unknown;
    };
    if !witness.is_empty() {
        let program = Script::from_bytes(&last);
        return if items.is_empty() && is_version_0(program) {
            version_0(program, witness)
        } else {
            Verdict::Unknown
        };
    }
    if items.len() == 1 && is_key(&last) {
        return walk(
            &key_hash_script(&last),
            vec![items.remove(0), last],
            Rules::Legacy,
        );
    }
    walk_a_script(&last, items, Rules::Legacy)
}

/// Walk `last` as the script of the other items, if it reads as one: the last item
/// of a bare spend is a signature or empty, and no script.
fn walk_a_script(last: &[u8], items: Vec<Vec<u8>>, rules: Rules) -> Verdict {
    let script = Script::from_bytes(last);
    if sig_shape(last, SigCtx::Ecdsa).is_none() && reads_a_signature(script) {
        walk(script, items, rules)
    } else {
        Verdict::Unknown
    }
}

fn behind_a_script_hash(redeem: &[u8], items: Vec<Vec<u8>>, witness: Vec<Vec<u8>>) -> Verdict {
    let script = Script::from_bytes(redeem);
    if is_version_0(script) {
        // BIP-141: the scriptSig is exactly the push of the program.
        if items.is_empty() {
            version_0(script, witness)
        } else {
            FAILS
        }
    } else if script.is_witness_program() {
        Verdict::Unknown
    } else if witness.is_empty() {
        walk(script, items, Rules::Legacy)
    } else {
        FAILS
    }
}

fn is_version_0(s: &Script) -> bool {
    s.is_witness_program() && s.as_bytes().first() == Some(&0x00)
}

/// A spend of a version 0 witness program.
fn version_0(program: &Script, mut witness: Vec<Vec<u8>>) -> Verdict {
    if program.is_p2wpkh() {
        let [_, key] = witness.as_slice() else {
            return FAILS;
        };
        let script = key_hash_script(key);
        // `OP_DUP OP_HASH160 <hash> ...` against `OP_0 <hash>`.
        if script.as_bytes()[3..23] != program.as_bytes()[2..22] {
            return FAILS;
        }
        return walk(&script, witness, Rules::V0);
    }
    if !program.is_p2wsh() {
        return Verdict::Unknown;
    }
    let Some(last) = witness.pop() else {
        return FAILS;
    };
    if sha256::Hash::hash(&last).to_byte_array() != program.as_bytes()[2..] {
        return FAILS;
    }
    walk(Script::from_bytes(&last), witness, Rules::V0)
}

/// A spend of a taproot output. The control block's commitment is not checked.
fn taproot(mut witness: Vec<Vec<u8>>) -> Verdict {
    if witness.len() >= 2 && witness.last().is_some_and(|e| e.first() == Some(&0x50)) {
        witness.pop();
    }
    let Some(last) = witness.pop() else {
        return FAILS;
    };
    let Some(leaf) = witness.pop() else {
        return match sig_shape(&last, SigCtx::Taproot) {
            Some(_) => Verdict::Holds,
            None => FAILS,
        };
    };
    if last.len() < 33 || (last.len() - 33) % 32 != 0 {
        return FAILS;
    }
    if last[0] & 0xfe != 0xc0 {
        return Verdict::Unknown;
    }
    walk(Script::from_bytes(&leaf), witness, Rules::Tapscript)
}

fn is_key(b: &[u8]) -> bool {
    matches!(
        (b.len(), b.first()),
        (33, Some(2 | 3)) | (65, Some(4 | 6 | 7))
    )
}

/// The P2PKH script of a public key: what BIP-143 runs for P2WPKH too.
fn key_hash_script(key: &[u8]) -> ScriptBuf {
    let mut s = vec![0x76, 0xa9, 0x14];
    s.extend(hash160::Hash::hash(key).to_byte_array());
    s.extend([0x88, 0xac]);
    ScriptBuf::from(s)
}

/// Does the script hold a signature check? A script that does not parse holds none.
fn reads_a_signature(s: &Script) -> bool {
    let Ok(all) = s.instructions().collect::<Result<Vec<_>, _>>() else {
        return false;
    };
    all.iter()
        .any(|i| matches!(i, Instruction::Op(o) if matches!(o.to_u8(), 0xac..=0xaf)))
}

/// The items a scriptSig pushes, or `None` where it holds anything but pushes.
fn pushes(script_sig: &Script) -> Option<Vec<Vec<u8>>> {
    script_sig
        .instructions()
        .map(|i| match i.ok()? {
            Instruction::PushBytes(b) => Some(b.as_bytes().to_vec()),
            Instruction::Op(o) => constant(o.to_u8()),
        })
        .collect()
}

/// `OP_1NEGATE` and `OP_1` to `OP_16`.
fn constant(op: u8) -> Option<Vec<u8>> {
    match op {
        0x4f => Some(vec![0x81]),
        0x51..=0x60 => Some(vec![op - 0x50]),
        _ => None,
    }
}

/// Why a walk ends before the script does.
enum Stop {
    Fails,
    Unknown,
}

struct Walk {
    rules: Rules,
    stack: Vec<Vec<u8>>,
    alt: Vec<Vec<u8>>,
    /// The empty items read as signatures so far.
    empty: usize,
    /// Those of them, by that count, that are taken as good ones.
    filled: Filled,
}

/// Which empty items a walk takes as good signatures.
#[derive(Clone, Copy)]
enum Filled {
    /// The ones whose bit is set.
    Bits(u64),
    /// The first so many.
    First(usize),
}

impl Filled {
    fn holds(self, n: usize) -> bool {
        match self {
            Filled::Bits(b) => n < 64 && (b >> n) & 1 == 1,
            Filled::First(k) => n < k,
        }
    }
}

/// More empty items than this are not tried in every combination.
const TRIED: usize = 6;

fn walk(script: &Script, items: Vec<Vec<u8>>, rules: Rules) -> Verdict {
    let (good, empty) = match pass(script, items.clone(), rules, Filled::Bits(0)) {
        (Ok(good), empty) => (good, empty),
        (Err(Stop::Fails), empty) => (false, empty),
        (Err(Stop::Unknown), _) => return Verdict::Unknown,
    };
    if good {
        return Verdict::Holds;
    }
    if !knows_every_opcode(script) {
        return Verdict::Unknown;
    }
    let holds = |f: Filled| matches!(pass(script, items.clone(), rules, f), (Ok(true), _));
    // A walk with a signature filled in may read further, so the first `TRIED`
    // places are tried whatever `empty` is. A `multi_a` counts: any of its places do.
    let signatures_missing = empty > 0
        && ((1..1u64 << TRIED).any(|b| holds(Filled::Bits(b)))
            || (TRIED..=100).any(|k| holds(Filled::First(k))));
    Verdict::Fails { signatures_missing }
}

/// One walk: does the script succeed, and how many empty items it read as signatures.
fn pass(
    script: &Script,
    items: Vec<Vec<u8>>,
    rules: Rules,
    filled: Filled,
) -> (Result<bool, Stop>, usize) {
    let mut w = Walk {
        rules,
        stack: items,
        alt: Vec::new(),
        empty: 0,
        filled,
    };
    let end = w.run(script).map(|()| {
        // A witness must leave exactly one item (BIP-141, BIP-342).
        let clean = rules == Rules::Legacy || w.stack.len() == 1;
        clean && w.stack.last().is_some_and(|e| truth(e))
    });
    (end, w.empty)
}

/// A failure counts only where the whole script is one this file can walk: past the
/// point of failure there may stand an `OP_SUCCESS` (BIP-342), which decides first.
fn knows_every_opcode(script: &Script) -> bool {
    script.instructions().all(|i| match i {
        Ok(Instruction::PushBytes(_)) => true,
        Ok(Instruction::Op(o)) => known(o.to_u8()),
        Err(_) => false,
    })
}

fn known(op: u8) -> bool {
    matches!(op,
        0x4f | 0x51..=0x61 | 0x63 | 0x64 | 0x67..=0x69 | 0x6b | 0x6c | 0x73 | 0x75 | 0x76
        | 0x7c | 0x82 | 0x87 | 0x88 | 0x92 | 0x93 | 0x9a..=0x9d | 0xa2 | 0xa6 | 0xa8..=0xaa
        | 0xac..=0xaf | 0xb1 | 0xb2 | 0xba)
}

/// Core's `CastToBool`: false is empty, all zero, or negative zero.
fn truth(e: &[u8]) -> bool {
    match e.split_last() {
        None => false,
        Some((last, rest)) => rest.iter().any(|b| *b != 0) || !matches!(*last, 0x00 | 0x80),
    }
}

fn boolean(b: bool) -> Vec<u8> {
    if b { vec![1] } else { Vec::new() }
}

impl Walk {
    fn pop(&mut self) -> Result<Vec<u8>, Stop> {
        self.stack.pop().ok_or(Stop::Fails)
    }

    /// A script number of at most 4 bytes. A longer one or one that is not
    /// minimal is left without an answer.
    fn pop_number(&mut self) -> Result<i64, Stop> {
        let e = self.pop()?;
        match e.as_slice() {
            [] => Ok(0),
            [.., 0x00 | 0x80] => match e.as_slice() {
                [.., before, _] if before & 0x80 != 0 && e.len() <= 4 => Ok(number(&e)),
                _ => Err(Stop::Unknown),
            },
            _ if e.len() <= 4 => Ok(number(&e)),
            _ => Err(Stop::Unknown),
        }
    }

    fn push_number(&mut self, n: i64) {
        let mut left = n.unsigned_abs();
        let mut e = Vec::new();
        while left > 0 {
            e.push((left & 0xff) as u8);
            left >>= 8;
        }
        if e.last().is_some_and(|b| b & 0x80 != 0) {
            e.push(0);
        }
        if n < 0 {
            if let Some(b) = e.last_mut() {
                *b |= 0x80;
            }
        }
        self.stack.push(e);
    }

    fn verify(&self, good: bool) -> Result<(), Stop> {
        if good { Ok(()) } else { Err(Stop::Fails) }
    }

    /// An empty item read as a signature: is it one of those taken as good?
    fn take_empty(&mut self) -> bool {
        self.empty += 1;
        self.filled.holds(self.empty - 1)
    }

    /// One signature against one key.
    fn signature(&mut self, sig: &[u8], key: &[u8]) -> Result<bool, Stop> {
        if self.rules == Rules::Tapscript {
            match key.len() {
                0 => return Err(Stop::Fails),
                32 => {}
                // A key type of the future, which any signature satisfies.
                _ => return Err(Stop::Unknown),
            }
        }
        if sig.is_empty() {
            return Ok(self.take_empty());
        }
        let ctx = if self.rules == Rules::Tapscript {
            SigCtx::Taproot
        } else {
            SigCtx::Ecdsa
        };
        // Not empty and no signature: BIP-66 and BIP-342 end the script there.
        if sig_shape(sig, ctx).is_none() {
            return Err(Stop::Fails);
        }
        Ok(self.rules == Rules::Tapscript || is_key(key))
    }

    /// `OP_CHECKMULTISIG`: every one of the `m` items it reads must be a signature.
    fn multisig(&mut self) -> Result<bool, Stop> {
        if self.rules == Rules::Tapscript {
            return Err(Stop::Fails);
        }
        let keys = self.pop_number()?;
        self.verify((0..=20).contains(&keys))?;
        for _ in 0..keys {
            self.pop()?;
        }
        let needed = self.pop_number()?;
        self.verify((0..=keys).contains(&needed))?;
        let mut all = true;
        for _ in 0..needed {
            let sig = self.pop()?;
            all &= if sig.is_empty() {
                self.take_empty()
            } else {
                sig_shape(&sig, SigCtx::Ecdsa).is_some()
            };
        }
        // BIP-147: the item it reads too many is empty.
        let dummy = self.pop()?;
        self.verify(dummy.is_empty())?;
        Ok(all)
    }

    fn run(&mut self, script: &Script) -> Result<(), Stop> {
        // One entry for each open `OP_IF`: does its branch run?
        let mut open: Vec<bool> = Vec::new();
        for i in script.instructions() {
            let runs = open.iter().all(|b| *b);
            let op = match i.map_err(|_| Stop::Unknown)? {
                Instruction::PushBytes(b) => {
                    if runs {
                        self.stack.push(b.as_bytes().to_vec());
                    }
                    continue;
                }
                Instruction::Op(o) => o.to_u8(),
            };
            match op {
                0x63 | 0x64 => {
                    let mut taken = false;
                    if runs {
                        let e = self.pop()?;
                        // BIP-342: the argument is exactly empty or 1.
                        if self.rules == Rules::Tapscript && !e.is_empty() && e != [1] {
                            return Err(Stop::Fails);
                        }
                        taken = truth(&e) == (op == 0x63);
                    }
                    open.push(taken);
                    continue;
                }
                0x67 => {
                    let last = open.last_mut().ok_or(Stop::Fails)?;
                    *last = !*last;
                    continue;
                }
                0x68 => {
                    open.pop().ok_or(Stop::Fails)?;
                    continue;
                }
                _ if !known(op) => return Err(Stop::Unknown),
                _ if !runs => continue,
                _ => {}
            }
            self.step(op)?;
        }
        self.verify(open.is_empty())
    }

    fn step(&mut self, op: u8) -> Result<(), Stop> {
        if let Some(e) = constant(op) {
            self.stack.push(e);
            return Ok(());
        }
        match op {
            // OP_NOP; the locks are the report's.
            0x61 | 0xb1 | 0xb2 => {}
            0x69 => {
                let e = self.pop()?;
                self.verify(truth(&e))?;
            }
            0x6b => {
                let e = self.pop()?;
                self.alt.push(e);
            }
            0x6c => {
                let e = self.alt.pop().ok_or(Stop::Fails)?;
                self.stack.push(e);
            }
            // OP_IFDUP, OP_DUP
            0x73 | 0x76 => {
                let e = self.stack.last().ok_or(Stop::Fails)?.clone();
                if op == 0x76 || truth(&e) {
                    self.stack.push(e);
                }
            }
            0x75 => {
                self.pop()?;
            }
            // OP_SWAP
            0x7c => {
                let (b, a) = (self.pop()?, self.pop()?);
                self.stack.extend([b, a]);
            }
            // OP_SIZE
            0x82 => {
                let len = self.stack.last().ok_or(Stop::Fails)?.len();
                self.push_number(len as i64);
            }
            // OP_EQUAL, OP_EQUALVERIFY
            0x87 | 0x88 => {
                let same = self.pop()? == self.pop()?;
                self.answer(same, op == 0x88)?;
            }
            // OP_0NOTEQUAL
            0x92 => {
                let n = self.pop_number()?;
                self.stack.push(boolean(n != 0));
            }
            0x93 | 0x9a..=0x9d | 0xa2 => {
                let (b, a) = (self.pop_number()?, self.pop_number()?);
                match op {
                    0x93 => self.push_number(a + b),
                    0x9a => self.stack.push(boolean(a != 0 && b != 0)),
                    0x9b => self.stack.push(boolean(a != 0 || b != 0)),
                    0x9c | 0x9d => self.answer(a == b, op == 0x9d)?,
                    _ => self.stack.push(boolean(a >= b)),
                }
            }
            0xa6 | 0xa8..=0xaa => {
                let e = self.pop()?;
                self.stack.push(match op {
                    0xa6 => ripemd160::Hash::hash(&e).to_byte_array().to_vec(),
                    0xa8 => sha256::Hash::hash(&e).to_byte_array().to_vec(),
                    0xa9 => hash160::Hash::hash(&e).to_byte_array().to_vec(),
                    _ => sha256d::Hash::hash(&e).to_byte_array().to_vec(),
                });
            }
            // OP_CHECKSIG, OP_CHECKSIGVERIFY
            0xac | 0xad => {
                let (key, sig) = (self.pop()?, self.pop()?);
                let good = self.signature(&sig, &key)?;
                self.answer(good, op == 0xad)?;
            }
            // OP_CHECKMULTISIG, OP_CHECKMULTISIGVERIFY
            0xae | 0xaf => {
                let good = self.multisig()?;
                self.answer(good, op == 0xaf)?;
            }
            // OP_CHECKSIGADD, which BIP-342 alone has.
            0xba => {
                if self.rules != Rules::Tapscript {
                    return Err(Stop::Fails);
                }
                let (key, n, sig) = (self.pop()?, self.pop_number()?, self.pop()?);
                let good = self.signature(&sig, &key)?;
                self.push_number(n + i64::from(good));
            }
            _ => return Err(Stop::Unknown),
        }
        Ok(())
    }

    /// The answer of a check: on the stack, or for its `VERIFY` form the end.
    fn answer(&mut self, good: bool, verify: bool) -> Result<(), Stop> {
        if verify {
            self.verify(good)
        } else {
            self.stack.push(boolean(good));
            Ok(())
        }
    }
}

/// A minimal script number of 1 to 4 bytes.
fn number(e: &[u8]) -> i64 {
    let mut n = 0i64;
    for (i, b) in e.iter().enumerate() {
        n |= i64::from(*b) << (8 * i);
    }
    let sign = 0x80i64 << (8 * (e.len() - 1));
    if n & sign != 0 { -(n & !sign) } else { n }
}
