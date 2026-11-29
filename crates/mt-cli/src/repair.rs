//! `mt repair` as a library call (mnemonic-toolkit `design/SPEC_repair_move.md`
//! §1.1): the code `mt repair` runs, for `mnemonic repair --mt1` to run in its
//! own process.
//!
//! [`run`] is `SPEC_mt_v0_1.md` decision 1f, unchanged. What the binary keeps
//! in statics (the exit bits it has noted, whether stdout has failed, the
//! first write error) is per call here, so two calls in one process share
//! nothing. The facts the binary's pre-main probe measures arrive in
//! [`RepairIo`] as values, and the caller prints the one write-failure line,
//! under its own name, after everything else ([`RepairOutcome`]).
//!
//! The same-file and world-readable guards look at the process's own fds 0
//! and 1, as they do in `mt`: the stdin and stdout given here must be those
//! streams whenever the request reads stdin or writes stdout.

use std::io::{Read, Write};
use std::path::PathBuf;

use crate::cli::{
    content_id_guard, explain_failure, in_with_dash_guard, input_endpoint, margin_report,
    read_input_bytes_from, render, separator_guard, set_notices, transliteration_notices,
    write_out_file_to,
};
use crate::exit::Exit;
use crate::refusal::Refusal;
use crate::{blocks, read_strings, validate};
use mt_codec::string_layer::pipeline;

/// The self-name `mt` itself passes.
pub const MT_REPAIR: &str = "mt repair";

/// What one `repair` run is asked to do: `mt repair`'s parsed flags, the
/// material the argv override admitted, and the name the run speaks as.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RepairRequest {
    /// `--in <PATH>`: read the strings from a file. `None` reads stdin.
    pub input: Option<PathBuf>,
    /// The `-` positional: stdin, named. Refused together with `--in` (64).
    pub stdin_dash: bool,
    /// `--out <PATH>`: write the corrected strings to a file created 0600,
    /// which overwrites. `None` writes stdout.
    pub out: Option<PathBuf>,
    /// `--elide-prefix`: elide every chunk but chunk 1, by chunk number.
    pub elide_prefix: bool,
    /// `--group-size <N>`.
    pub group_size: Option<usize>,
    /// `--separator <S>`: whitespace only, never a newline (64 otherwise).
    pub separator: String,
    /// `--allow-world-readable`: proceed though stdout is a world-readable
    /// file (§8.2h).
    pub allow_world_readable: bool,
    /// What `--allow-argv-secret` admitted, already stripped from argv: the
    /// bytes `--in` would have read, one string per line.
    pub material: Option<Vec<u8>>,
    /// The name the run speaks as: [`MT_REPAIR`], or `"mnemonic repair"`.
    /// It replaces `mt repair` in the notice and in refusals; mt's other
    /// self-references ("mt read", "mt verify") stay.
    pub self_name: &'static str,
}

impl RepairRequest {
    /// `mt repair` with no flags (stdin, stdout, the separator `" "`), speaking
    /// as `self_name`.
    #[must_use]
    pub fn new(self_name: &'static str) -> Self {
        Self {
            input: None,
            stdin_dash: false,
            out: None,
            elide_prefix: false,
            group_size: None,
            separator: " ".to_string(),
            allow_world_readable: false,
            material: None,
            self_name,
        }
    }
}

/// The streams one run uses, and what the caller measured about stdout
/// before anything was written.
#[non_exhaustive]
pub struct RepairIo<'a> {
    /// Read when the request names neither `--in` nor admitted material.
    pub stdin: &'a mut dyn Read,
    /// The raw process stdout. Each write is flushed and checked; after the
    /// first failure nothing more is written.
    pub stdout: &'a mut dyn Write,
    /// Notices, warnings and refusals. A failed stderr write is ignored.
    pub stderr: &'a mut dyn Write,
    /// stdout is a terminal (no bearer warning, no world-readable check).
    pub stdout_is_terminal: bool,
    /// fd 1 was closed at exec, from the caller's pre-main probe. Nothing is
    /// written to stdout; the first write records EBADF.
    pub stdout_closed_at_start: bool,
    /// fd 1 is open but not writable (`fcntl(F_GETFL)`, measured before any
    /// write). Treated as `stdout_closed_at_start` is.
    pub read_only: bool,
}

impl<'a> RepairIo<'a> {
    /// These streams, with stdout taken to be a writable non-terminal.
    pub fn new(
        stdin: &'a mut dyn Read,
        stdout: &'a mut dyn Write,
        stderr: &'a mut dyn Write,
    ) -> Self {
        Self {
            stdin,
            stdout,
            stderr,
            stdout_is_terminal: false,
            stdout_closed_at_start: false,
            read_only: false,
        }
    }
}

/// How a run ended.
#[derive(Debug)]
#[non_exhaustive]
pub struct RepairOutcome {
    /// The whole exit status (exit-code spec §3): the refusal's class or 0,
    /// plus REPAIRED (16) once every check passed, plus IO (32) once if a
    /// write failed. Usage (64) never combines.
    pub code: u8,
    /// The first failed stdout or `--out` write, other than a closed pipe.
    /// The caller prints `<name>: cannot write the output: <this>` as the
    /// last stderr line; [`run`] prints no such line.
    pub write_error: Option<std::io::Error>,
}

/// Run `mt repair` (decision 1f) once.
///
/// **REPAIRED (16) is noted only after every check has passed.** A refusal
/// after a correction is 2 alone, never 18: `repair` prints nothing then, and
/// exit-code spec R1 exempts it from "16 survives a later failure". `verify`
/// notes 16 before its content-id check; this verb must not.
///
/// Everything about the OUTPUT channel is judged before a byte of input is
/// read: the separator (64), the same file as input and output (8), and a
/// world-readable stdout file (8). The output is bearer strings to engrave, so
/// these are `encode`'s rules, not `decode`'s warnings.
pub fn run(req: &RepairRequest, io: &mut RepairIo<'_>) -> RepairOutcome {
    let mut call = Call {
        io,
        self_name: req.self_name,
        noted: Exit::OK,
        closed: false,
        write_error: None,
    };
    let outcome = match repair(req, &mut call) {
        Ok(()) => Exit::OK,
        Err(refusal) => {
            let text = call.retitle(refusal.to_string());
            let _ = call.io.stderr.write_all(text.as_bytes());
            refusal.class
        }
    };
    let mut code = outcome;
    if outcome != Exit::USAGE {
        code |= call.noted;
    }
    if call.write_error.is_some() {
        code |= Exit::IO;
    }
    RepairOutcome {
        code: code.to_exit_code(),
        write_error: call.write_error,
    }
}

/// One run's state: what `out.rs` keeps in statics for the binary.
struct Call<'r, 'a> {
    io: &'r mut RepairIo<'a>,
    self_name: &'static str,
    noted: Exit,
    closed: bool,
    write_error: Option<std::io::Error>,
}

impl Call<'_, '_> {
    /// `out::stdout_write`, per call: write and flush, and after the first
    /// failure write nothing.
    fn stdout_write(&mut self, text: &str) {
        if self.closed {
            return;
        }
        if self.io.stdout_closed_at_start || self.io.read_only {
            self.failed(std::io::Error::from_raw_os_error(9));
            return;
        }
        let r = self
            .io
            .stdout
            .write_all(text.as_bytes())
            .and_then(|()| self.io.stdout.flush());
        if let Err(e) = r {
            self.failed(e);
        }
    }

    /// `out::failed`: a closed pipe only stops the output (S1b).
    fn failed(&mut self, e: std::io::Error) {
        self.closed = true;
        if e.kind() != std::io::ErrorKind::BrokenPipe && self.write_error.is_none() {
            self.write_error = Some(e);
        }
    }

    /// The text with `mt repair` spoken as the caller's name.
    fn retitle(&self, text: String) -> String {
        if self.self_name == MT_REPAIR {
            text
        } else {
            text.replace(MT_REPAIR, self.self_name)
        }
    }
}

fn repair(req: &RepairRequest, call: &mut Call<'_, '_>) -> Result<(), Refusal> {
    const VERB: &str = "repair";
    separator_guard(&req.separator, VERB)?;
    in_with_dash_guard(req.input.is_some(), req.stdin_dash, VERB)?;
    // §8.2i: writing over the typed strings would destroy the record of the
    // damaged plates, which is the evidence if a correction was wrong.
    validate::same_file_guard(
        VERB,
        match req.out.as_deref() {
            Some(p) => mnemonic_io_lib::write::Endpoint::Path(p),
            None => mnemonic_io_lib::write::Endpoint::Stdout,
        },
        input_endpoint(req.input.as_deref(), req.material.is_some()),
    )?;
    // §8.2h where `encode` judges it (stdout redirected), but BEFORE reading,
    // so it is 8 alone.
    let destination =
        mnemonic_io_lib::channel::destination(req.out.is_some(), call.io.stdout_is_terminal);
    if destination == mnemonic_io_lib::Destination::Stream {
        validate::world_readable_stdout_guard(
            req.allow_world_readable,
            blocks::Form::Strings,
            VERB,
        )?;
    }

    let bytes = read_input_bytes_from(
        &req.input,
        req.material.clone(),
        VERB,
        &mut *call.io.stdin,
        &mut *call.io.stderr,
    )?;
    let text = crate::cli::input_text(bytes, VERB)?;
    let read = read_strings::read(&text, VERB)?;
    let strings = read.strings.clone();
    let set =
        pipeline::decode_partial(&strings).map_err(|e| explain_failure(&strings, VERB, &e))?;
    partial_unreadable_guard(&set, &strings, VERB)?;
    padding_guard(&set.chunks, VERB)?;
    if let Some(bytes) = set.bytes() {
        content_id_guard(&bytes, &set.chunks, VERB)?;
    }

    // Every check passed: only now is the bit noted.
    if set.chunks.iter().any(|c| c.corrected > 0)
        || set.duplicates.iter().any(|d| d.discarded_corrections > 0)
    {
        call.noted |= Exit::REPAIRED;
    }

    // Buffered, so the bearer warning that follows can be set off by a blank
    // line whichever notice came last (a clean partial set ends on
    // `No correction applied.` with none).
    let mut notices: Vec<u8> = Vec::new();
    let _ = write!(notices, "{}", repair_notice(&set, &read));
    transliteration_notices(&read, &mut notices);
    set_notices(&set.duplicates, &set.unreadable, VERB, &mut notices);
    margin_report(&set.chunks, &read, &mut notices);
    if !notices.is_empty() && !notices.ends_with(b"\n\n") {
        notices.push(b'\n');
    }
    let notices = call.retitle(String::from_utf8_lossy(&notices).into_owned());
    let _ = call.io.stderr.write_all(notices.as_bytes());

    // The canonical strings (each one `is_canonical`, by `padding_guard`), in
    // chunk order, in `encode`'s layout; elided by chunk number.
    let canonical: Vec<String> = set.chunks.iter().map(|c| c.canonical_string()).collect();
    let elide: Vec<bool> = set
        .chunks
        .iter()
        .map(|c| req.elide_prefix && c.header.index > 0)
        .collect();
    let mut body = String::new();
    for line in render(&canonical, &elide, req.group_size, &req.separator) {
        body.push_str(&line);
        body.push('\n');
    }
    match (destination, req.out.as_deref()) {
        (mnemonic_io_lib::Destination::File, Some(path)) => {
            if let Err(text) = write_out_file_to(
                path,
                &body,
                blocks::Form::Strings,
                blocks::Writer::Repair,
                &mut *call.io.stderr,
            ) {
                if call.write_error.is_none() {
                    call.write_error = Some(std::io::Error::other(text));
                }
            }
        }
        (mnemonic_io_lib::Destination::Stream, _) | (mnemonic_io_lib::Destination::File, None) => {
            let _ = writeln!(
                call.io.stderr,
                "{}",
                blocks::redirected_output_warning(
                    blocks::Form::Strings,
                    None,
                    blocks::Writer::Repair
                )
            );
            call.stdout_write(&body);
        }
        (mnemonic_io_lib::Destination::Terminal, _) => call.stdout_write(&body),
    }
    Ok(())
}

/// R7 of decision 1f: a string `mt` could not read, where the strings that
/// did read are a PARTIAL set. The unreadable string may be one of the
/// missing chunks, so nothing is printed: 2, in `explain_failure`'s words.
fn partial_unreadable_guard(
    set: &mt_codec::string_layer::pipeline::PartialSet,
    strings: &[String],
    verb: &str,
) -> Result<(), Refusal> {
    if set.is_complete() || set.unreadable.is_empty() {
        return Ok(());
    }
    let missing = set.missing().first().map_or(1, |i| i + 1);
    Err(explain_failure(
        strings,
        verb,
        &mt_codec::Error::MissingChunk {
            missing,
            count: set.count,
        },
    ))
}

/// Decision 1f's padding rule: `repair` prints only strings that re-encode to
/// themselves. A BCH-valid string whose padding bits are not zero is one no
/// conforming encoder writes; `verify` accepts it (0), `repair` refuses it
/// (2), because its output is what gets engraved. After a correction it is
/// the likeliest sign the correction is wrong.
fn padding_guard(chunks: &[mt_codec::DecodedChunk], verb: &str) -> Result<(), Refusal> {
    let Some(c) = chunks.iter().find(|c| !c.is_canonical()) else {
        return Ok(());
    };
    let n = c.input_position;
    let (tail, why) = if c.corrected > 0 {
        (
            " — this correction may be wrong",
            "BCH corrected this string into one whose padding bits (the bits after \
             its last payload byte) are not zero. No conforming encoder writes such \
             a string, so the likeliest cause is that it took more than 4 damaged \
             symbols and BCH \"repaired\" it into a different valid string.",
        )
    } else {
        (
            "",
            "Its checksum holds, but the bits after its last payload byte are not \
             zero, and no conforming encoder writes such a string. mt repair prints \
             only strings that re-encode to themselves, because its output is what \
             gets engraved.",
        )
    };
    Err(Refusal::new(
        Exit::INVALID,
        verb,
        "§1.1",
        format!("string {n} of the input has padding bits that are not zero{tail}"),
        why,
    )
    .with_remedy(
        "Re-read that plate from the steel, character by character, and compare \
         it with what was typed. Keep the plate.",
    ))
}

/// `chunk 7` / `chunks 2, 7`, 1-based.
fn chunk_list(indices: &[usize]) -> String {
    let nums: Vec<String> = indices.iter().map(|i| (i + 1).to_string()).collect();
    format!(
        "chunk{} {}",
        if nums.len() == 1 { "" } else { "s" },
        nums.join(", ")
    )
}

/// Decision 1f's notice, NORMATIVE wording. It leads stderr.
fn repair_notice(
    set: &mt_codec::string_layer::pipeline::PartialSet,
    read: &read_strings::ReadStrings,
) -> String {
    use core::fmt::Write as _;
    let n = set.count;
    let id = set.chunk_set_id;
    let corrected: Vec<&mt_codec::DecodedChunk> =
        set.chunks.iter().filter(|c| c.corrected > 0).collect();
    let damaged_dups: Vec<usize> = set
        .duplicates
        .iter()
        .filter(|d| d.discarded_corrections > 0)
        .map(|d| d.index)
        .collect();
    let symbols = |k: usize| format!("{k} symbol{}", if k == 1 { "" } else { "s" });
    let dup_lines = |out: &mut String| {
        if damaged_dups.len() == 1 {
            let _ = writeln!(
                out,
                "  No printed string needed correction. mt discarded a damaged copy of\n  \
                 {} and printed the copy that needed none: re-cut the discarded plate.",
                chunk_list(&damaged_dups)
            );
        } else {
            let _ = writeln!(
                out,
                "  No printed string needed correction. mt discarded damaged copies of\n  \
                 {} and printed the copies that needed none: re-cut the discarded plates.",
                chunk_list(&damaged_dups)
            );
        }
    };
    let handled = |out: &mut String| {
        if !read.notes.is_empty() {
            let _ = writeln!(
                out,
                "  mt read some characters differently (below); the printed strings carry \
                 what mt read."
            );
        }
        if !set.duplicates.is_empty() {
            let _ = writeln!(out, "  A duplicate copy was set aside (below).");
        }
        if !set.unreadable.is_empty() {
            let _ = writeln!(
                out,
                "  A string mt could not read was set aside (below); the set is complete \
                 without it."
            );
        }
    };
    let mut out = String::new();

    if !set.is_complete() {
        let present: Vec<usize> = set.chunks.iter().map(|c| c.header.index).collect();
        let _ = writeln!(
            out,
            "mt repair: PARTIAL — {} of {n}, set {id:#07x}. These strings are UNCHECKED.",
            chunk_list(&present)
        );
        let _ = writeln!(
            out,
            "  The transaction cannot be checked until every chunk is present. KEEP the\n  \
             damaged plates. When every plate is found, run mt verify on the whole set."
        );
        for c in &set.chunks {
            let _ = write!(
                out,
                "  string {} of the input → chunk {} of {n}",
                c.input_position,
                c.header.index + 1
            );
            if c.corrected > 0 {
                let _ = write!(out, "   ({} corrected)", symbols(c.corrected));
            }
            out.push('\n');
        }
        // I-A: EVERY corrected string, wherever the correction landed: a
        // miscorrection can keep a damaged header while repairing elsewhere.
        for c in &corrected {
            let p = c.input_position;
            let _ = writeln!(
                out,
                "  String {p} was corrected: its chunk number, count and set id are unconfirmed\n  \
                 until the set is complete."
            );
            if c.corrected_positions
                .iter()
                .any(|&q| q < mt_codec::consts::HEADER_SYMBOLS)
            {
                let _ = writeln!(out, "  A correction in string {p} landed in its header.");
            }
        }
        if corrected.is_empty() {
            if damaged_dups.is_empty() {
                let _ = writeln!(out, "  No correction applied.");
                handled(&mut out);
            } else {
                dup_lines(&mut out);
            }
        }
        return out;
    }

    if corrected.is_empty() && damaged_dups.is_empty() {
        let _ = writeln!(
            out,
            "mt repair: no correction applied — {n} chunks, set {id:#07x}, transaction \
             re-derives its id."
        );
        handled(&mut out);
        return out;
    }

    let _ = writeln!(
        out,
        "mt repair: CORRECTED — {n} chunks, set {id:#07x}, transaction re-derives its id."
    );
    if corrected.is_empty() {
        dup_lines(&mut out);
    } else {
        let k = corrected.len();
        let _ = writeln!(
            out,
            "  These strings are CORRECTED, not verified. BCH repaired {k} chunk{}. A string\n  \
             damaged in more than 4 places can be \"repaired\" into a different valid string,\n  \
             and the id check does not cover the witness (the signatures).",
            if k == 1 { "" } else { "s" }
        );
    }
    let _ = writeln!(
        out,
        "  KEEP the damaged plates. Do not discard or re-use them until this transaction\n  \
         has confirmed: they are the only evidence if a correction was wrong.\n  \
         Running mt verify on plates re-cut from these strings proves only that the\n  \
         re-cut matches these strings."
    );
    if !corrected.is_empty() {
        out.push('\n');
        for c in &corrected {
            let _ = writeln!(
                out,
                "  string {} of the input → chunk {} of {n}   ({} corrected)",
                c.input_position,
                c.header.index + 1,
                symbols(c.corrected)
            );
        }
    }
    out
}
