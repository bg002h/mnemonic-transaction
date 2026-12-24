# FIX_stdio_contract: mt stdio contract (§6j J2, J3, J6, J8, J9)

Small-fix track. Repo mnemonic-transaction, branch `fix/stdio-contract-mt-1210` from main `b12c9463` (mt-cli 0.4.1).
Crate `mt-cli`. No new flag, verb or exit code. No wire, codec or vector change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-10.

**Resolved: one STOP (§2 Q1).** §2 Q1 was a safety point that neither §6j nor the architect decides for mt: whether
stdin can be "the same file" as `--out`. Ruled (B) by the coordinator 2026-12-10 (provisional, Brian's morning
list): J8 applies to `mt encode` only, and `mt repair` keeps its §8.2i refusal. Every point is decided here.

Sources that bind:
- mnemonic-engrave `design/SPEC_constellation_cli_uniformity.md` §6j, the script contract (`### 6j` at line 1444),
  at master `1be78b8f`. The §6j text last changed at `506fdbdb`. §6h governs path quoting. The rules used here are
  J2, J3, J6, J8 and J9. The reference for §6h quoting is me's `shell_word` (`crates/me-cli/src/main.rs:2104` at
  `1be78b8f`).
- Coordinator `agent-reports/architect-stdio-contract-1208.md` §D item 5 (mt; manual `47-mt.md`), its §B rows 11,
  15, 30, 35 and 39, and its §C item 4 (mt): "`--in - -` follows J2" and "`--transaction -` while the strings also
  come from stdin is refused by J2".
- Precedents for the same contract:
  - mnemonic-key `design/FIX_stdio_contract.md` (mk#57). Its structure, rows runner, `<J2p>` remedy and replace
    notice rule are followed here.
  - mt's own `design/FIX_in_dash_stdin.md` (§6j J1). Its D2 left `--in - -` at the §10.10 two-inputs text until this
    fix.

**Scope.** This fix covers:
- J2, two stdin readers in one command (architect row 11, §C item 4);
- J3, the terminal hint on the reading verbs (row 15);
- J6, `--out -` on `encode` and `repair` (row 30);
- J8, the replace notice for mt's one writer, `write_out_file_to` (`encode --out` and `repair --out`) (row 35,
  "all writers");
- J9, an unreadable `--in` or `--transaction` file named by its flag (row 39).

It also keeps mt's world-readable stdout refusal (§8.2h, exit 8): `--out -` is judged as stdout is (D9). D14 says
how `--out /dev/stdout > f` meets that refusal.

**Dropped:** none. Every row was re-measured on `b12c9463` and is still open (§1).

**Out of scope:**
- Anything that needs `--passphrase-exact` or a passphrase-ask remedy. mt reads no passphrase.
- J4: mt's readers already accept a leading BOM (measured on `b12c9463`, not an architect row).
- J9 for the `--out` write failure, the §8.2i same-file refusals and the file-mode warning. Those still print the
  path through `shown_path` (FOLLOWUPS `[mt-stdio-j9-out-paths]`).
- J3 on `mt repair` (hidden and deprecated; its reader is the library that `mnemonic repair --mt1` uses) and on
  `mt encode`, which keeps its own terminal welcome (D7).
- `mnemonic repair --mt1` (mnemonic-toolkit). It inherits D10-D13 and D16 through the shared library when tk's
  mt-cli pin moves (§8, `[mt-stdio-tk-pin-bump-inherits]`).

**Ruling (Brian, 2026-12-09, verbatim):** "A user must be able to see a seed they type anywhere and everywhere.
Otherwise they will make a mistake." mt reads no seed, but the rule holds for every typed input here. No mt read
turns echo off, and this fix adds no discard on any read. R26 pins that a typed mt1 string stays visible at a
terminal.

## 1. The defect (measured at b12c9463)

Rows refer to §5. The full output is in the appendix.

- **J2.**
  - `mt decode - - < v0.txt` exits 64 with clap's `error: unexpected argument 2 (1 character) found`. That text
    does not say stdin is read once (R1). So do `verify`, `inspect`, `encode` and `repair` (R3, R4, R5, R7). With
    `--in FILE`, the error is the same, at argument 4 (R16, R19).
  - `mt decode --in - -` and `mt encode --in - -` exit 64 with `REFUSED — §10.10, --in and `-` name two different
    inputs`. But `--in -` is stdin since FIX_in_dash_stdin, so "a file" and "two different inputs" are no longer
    true (R2, R6).
  - `mt verify --transaction - < v0.txt` reads the strings from stdin, finds stdin empty for the transaction, and
    exits 2 with `REFUSED — §8.2e, input is not a PSBT or a raw transaction (0 bytes)` (R8). `--in -` and `-` beside
    `--transaction -` do the same (R9, R10).
- **J3.** `mt decode`, `mt decode -`, `mt verify --in -`, `mt inspect` and `mt verify --transaction -` at a
  terminal wait with no line (R20-R24: 0). `mt encode` prints its welcome (R28, pin).
- **J6.** `mt encode --out -` writes a 0600 file named `-`, leaves stdout empty and says the strings `went into -`
  (R30). `mt repair --out -` does the same (R33). `--out - > f` under umask 022 exits 0 and writes `./-`, while
  `> f` alone is refused with exit 8, §8.2h (R31).
- **J8.** Replacing an existing `--out` file prints nothing about it (R40, R41, R43-R48, R51). The in==out refusals
  already hold (R52-R54, pins).
- **J9.** `mt decode --in /nonexistent` prints the path: `mt decode: REFUSED — §1.1e, cannot read /nonexistent`
  (R60, R61). So do `encode`, `verify`, `inspect` and `repair` (R62, R64), `verify --transaction` (R63) and `--in
  ./-` (R66). A dense `--in` value is named by position, `cannot read the --in value (argument 3, 40 characters)`
  (R65).

Re-measured on `b12c9463` (ruling 1 of the brief). All five architect rows are still open:
- Row 11: R1, exit 64, `error: unexpected argument 2 (1 character) found`.
- Row 15: R20 prints 0.
- Row 30: R30 prints `a file ./- exists`.
- Row 35: R40 prints 0.
- Row 39: R60 prints 1. This row changed since the architect measured it: the message now prints the path as typed
  (`cannot read /nonexistent`) where it printed `cannot read -` (FIX_in_dash_stdin made `--in -` stdin).

None is dropped.

## 2. The rule (decided here; every point is in a RED row)

mt prints every refusal as a `Refusal` (`refusal.rs`). The headline is `mt <verb>: REFUSED — <section>, <verdict>`.
A blank line follows, then the mechanism wrapped at 68 columns with a two-space indent, then a blank line and the
remedy, wrapped the same way. §6j's `<tool>: ` form therefore reads `mt <verb>: REFUSED — §10.10, ` on mt's J2
refusals (W1). The J2 sentence is the verdict, and §6j's J2 test string (`both read stdin, and stdin can be read
once`) is in the headline. The non-error lines (the J3 hint and the replace notice) carry `mt: `.

### J2 stdin is read once

D1. The stdin places of a command, in this order:
    - `--in`, when its value is exactly `-`;
    - each positional word that is exactly `-`;
    - `the input (stdin, as none is named)`. This is a place only on `verify` with `--transaction -`, when there is
      no `--in`, no positional `-` and no argument material, so that the strings come from stdin by default;
    - `--transaction`, when its value is exactly `-` (`verify` only).

    When two or more places are present, the verb is refused with exit 64 (`Exit::USAGE`) before anything is read.
    `<A>` and `<B>` name the first two places. Stdout is empty.
    - `--in` and `--transaction` are named by the flag.
    - A positional is named by its place among all the command's positional words, as typed:
      `the first positional`, `the second positional`, and so on. The positional words are the argv words after
      the verb that are neither options nor the value of one of the verb's value options (`value_options(verb)`,
      the list `argv_intake` uses), with argument material included. So `mt decode "$S1" - -` names `the second
      positional and the third positional` (R11).
    - Ordinals use the words `first` to `tenth`, then the numeral with its English suffix (`11th`, `12th`, `13th`,
      `21st`, `22nd`, `23rd`, `101st`, `111th`), as md and mk do.
    - The hidden positional (`stdin_dash` in `ReadArgs`, `EncodeArgs` and `RepairArgs`) accepts the word `-` any
      number of times (`value_parser = ["-"]` stays), so clap no longer refuses the second `-`. Once the field is a
      `Vec`, clap sends every later positional into that one argument, so a word that is not `-` after `-` stops
      being `UnknownArgument` and becomes `InvalidValue` for `'[-]...'` (measured with clap 4.6.6, mt's pinned
      version). Through `clap_error_text` (`cli.rs`, the `_ =>` arm), `mt verify - <40-char junk>` prints `error:
      argument 3 (40 characters) is not a value mt accepts for '[-]...'` and `  [possible values: -]`, where it
      printed `error: unexpected argument 3 (40 characters) found`; a lone stray positional reads `'[-]...'` where
      it read `'[-]'`. This is decided: no custom parser keeps `UnknownArgument` (§4, W1, §6 `refusals.rs:2567`).
D2. The texts. The verdict is `<A> and <B> both read stdin, and stdin can be read once`, and the section is
    `§10.10`. There are two forms, chosen by the pair:
    - `<J2s>`, when neither place is `--transaction` (the strings twice). The mechanism is "Both name standard
      input, and mt reads standard input once, to its end: a second reader would find it empty." and the remedy is
      "Give `-` once." (mk's `<J2p>`).

      R1, verbatim:

          mt decode: REFUSED — §10.10, the first positional and the second positional both read stdin, and stdin can be read once

            Both name standard input, and mt reads standard input once, to its
            end: a second reader would find it empty.

            Give `-` once.

    - `<J2t>`, when `<B>` is `--transaction`. The mechanism is "The strings and the transaction would both come from
      standard input, and mt reads standard input once, to its end: the second reader would find it empty." and
      the remedy is "Name one of them as a file: --in FILE for the strings, with no `-` beside it, or
      --transaction FILE for the transaction."

      R8, verbatim:

          mt verify: REFUSED — §10.10, the input (stdin, as none is named) and --transaction both read stdin, and stdin can be read once

            The strings and the transaction would both come from standard input,
            and mt reads standard input once, to its end: the second reader
            would find it empty.

            Name one of them as a file: --in FILE for the strings, with no `-`
            beside it, or --transaction FILE for the transaction.

    §6j's own remedy ("Give `-` to one of them and a file to the other.") is not used. An mt positional is an mt1
    string, never a file name, so "a file to the other" cannot be followed for a positional. Both remedies here
    can be followed as printed: `mt decode - < v0.txt` (R12), `mt verify --in v0.txt --transaction - < tx.hex` (R13)
    and `mt verify - --transaction tx.hex < v0.txt` (R14) exit 0. The texts hold flag names, ordinals and `-`
    only, never argument text.
D3. Where the check runs. It is one function, `stdin_once_guard` in `src/cli.rs`, returning
    `Result<(), Refusal>` (so `scripts/mutate-refusals.sh` can neuter it).
    - `decode` (2307), `verify` (2483), `inspect` (2810) and `encode` (923) call it immediately after their
      `in_with_dash_guard` call (2311, 2488, 2814, 934). Each verb's earlier usage checks therefore come first, so
      `mt decode --transaction - - -` keeps `--transaction has no meaning for `decode`` (R18).
    - `in_with_dash_guard` is now called with `has_in` true only when `--in` names a path, meaning it is present and
      not exactly `-`. So `--in - -` reaches D1 (R2, R6), while `--in v0.txt - -` keeps today's §10.10 text "--in
      and `-` name two different inputs" (R16). That text's remedy, followed, gives a command that D1 judges. Its
      first half, "Drop `-` to read the file", read as dropping one `-`, gives `--in FILE -`, which gets the same
      refusal again; it fails closed, and the text is not new (FOLLOWUPS `[mt-in-file-dash-dash-remedy]`).
    - On `encode` it runs before `argv_two_inputs_guard` (937).
    - The §8.2f argument block is printed before it. `main` (592) works out D1's places from the parsed command
      before it prints that block, and when D1 will refuse it prints the block with `reading` false (the "It was not
      taken as …" form), as it does today for `encode`'s two-inputs case (`two_inputs`, 680).
    - `mt repair`: `cli.rs` `repair()` (804) calls it before `crate::repair::run`, but only when `--in` is absent or
      exactly `-`. A refusal is printed, then `repair_deprecation_note()`, and the function returns 64. So
      `mt repair - -` gives `<J2s>` and the note (R7). `mt repair --in v0.txt - -` keeps the library's §10.10 text
      and the note (R19). Because it runs before `repair::run`, J2 comes before the library's `separator_guard`:
      `mt repair --separator . - -` gives J2 where `mt encode --separator . - -` gives the separator refusal. Both
      are 64 and both remedies can be followed (W6; FOLLOWUPS `[mt-repair-j2-before-separator]`).
    - The library (`repair::run`, used by `mnemonic repair --mt1`) is unchanged.
D4. A J2 refusal comes before any J3 hint (R27: the one matching line is the J2 headline) and before any read.

### J3 terminal hint

D5. `decode`, `verify` and `inspect`: when stdin is a terminal (`std::io::IsTerminal`) and the strings are about
    to be read from stdin, one stderr line is printed first. The strings are read from stdin when there is no
    `--in` file and either there is no argument material or a `-` was given. The line is
    `mt: reading <what> from stdin — end with Ctrl-D. (Or give it with <flag> FILE.)`. There is no refusal, and the
    exit code is unchanged.

    | read | `<what>` | `<flag>` | rows |
    |---|---|---|---|
    | `decode`, `verify`: the strings (`read_input_bytes`, 1854) | `the mt1 strings, one per line,` | `--in` | R20, R21, R22 |
    | `inspect`: strings or a transaction (`read_input_bytes`, called at 2836) | `the mt1 strings, one per line, or a transaction` | `--in` | R23 |
    | `verify --transaction -` (the read at about 2520) | `the transaction` | `--transaction` | R24 |

    The line is printed by the binary-only wrapper `read_input_bytes` (1854), not by `read_input_bytes_from`
    (1871), because `repair::run` calls the latter. The `--transaction -` read prints its line itself.
    - Off a terminal nothing is printed (R25).
    - The terminal is not touched, so what is typed is shown (R26, the brief's ruling 3).
    - The line is written with `eprintln!` or `out::stderr_write` and holds no input.
D6. `mt repair` gets no hint at a terminal (R29, pin). Its reader is the library's, which `mnemonic repair --mt1`
    shares, and tk's J3 work owns that reader (FOLLOWUPS `[mt-stdio-repair-no-tty-hint]`).
D7. `mt encode` keeps its terminal welcome (`blocks::welcome_if_tty`), which begins `mt encode: reading a
    transaction from stdin.` and tells the holder to press Ctrl-D or pass a file with `--in`. No second line is
    added (R28, pin; W10; FOLLOWUPS `[mt-encode-welcome-not-j3-text]`).

### J6 `--out -`

D8. `--out` whose value is exactly the one byte `-` is "no `--out`".
    - `encode` maps it to `None` at the top of `encode()`, before `same_file_guard` (950) and every other use of
      `args.out`.
    - `cli.rs` `repair()` maps it to `None` before it fills `req.out`.

    Stdout, every stderr line and the exit code are those of the same command without `--out` (R30 = O30, R33 =
    O33). No file is written.
D9. `--out -` is judged as stdout is. With stdout redirected to a group- or world-readable file, the §8.2h
    refusal applies, exit 8, and nothing is written (R31: `--out - > f` under umask 022 prints `1` for
    `REFUSED — §8.2h` and leaves no `./-`).
D10. `./-` is the file named `-` (R32, pin). `mt encode --json --out -` keeps `--json has no meaning for `encode``,
     exit 64 (R34, pin): `--json` is refused on `encode` before `--out` is looked at.

### J8 replace notice

D11. `write_out_file_to` (1516) prints one stderr line, `<prog>: replaced <name>`, when both of these hold:
     - before the write, the target was an existing regular file. This is the `before` state that the function
       already takes (`TargetState::look`, which follows a symlink), read as `TargetState::Regular`. It counts only
       when `stdio_alias_of(path)` is `None` (brief ruling 4);
     - `write_private` then returns `Ok`.

     The exit code is unchanged.
     - `<prog>` is the first word of `surface`. That is `mt` for `mt encode` and `mt repair`, and `mnemonic` for a
       library caller whose self-name is `mnemonic repair`.
     - `stdio_alias_of` is the private test in mnemonic-io-lib 0.1.5 `src/write.rs` that `write_private` uses
       (`spelled_alias` 160, `stdio_alias_of` 177, `alias_fd` 204). It is copied into mt-cli as md and mk did. On
       a target that is not unix, the alias test is `None`. A regular file under `/dev/shm` is noticed like any
       other (R51).
D12. `<name>`. The first rule that applies wins:
     - a dense value (`validate::dense_value`) is named as the bearer warning names it, by `validate::shown_path`:
       `the --out value (argument N, L characters)` (R47). mt's dense rule binds every line that shows a typed value
       (SPEC_mt §8.2f, "*`mt`'s own messages name a dense value by position.*");
     - a path that is not UTF-8, or holds an ASCII control character or a backslash, gets the placeholder `the
       --out file` (R45, a tab in the name);
     - a path that begins with `-` gets `./` in front (R44);
     - a path made only of `A-Z a-z 0-9 _ . / , : @ + -` is printed as it is (R40);
     - any other path is single-quoted, each `'` written `'\''` (R43).

     This is a new `shell_word`, which follows me's rule. A symlink is named as given (R46: `mt: replaced l.txt`,
     and `l.txt` is still a link).
D13. Where the line falls. It is printed right after `write_private` returns `Ok`, immediately before
     `redirected_output_warning`, so it is the line above `WARNING: the strings went into <name> — …` (R41, R48).
     mt prints its report, legend and warnings before it writes, so the line follows them. §6j J8 says "before the
     verb's own success lines"; mt's report precedes the write, and this is logged as W5.
     No line is printed:
     - for a new file (R42);
     - when the write fails (R49: today's `mt: cannot write the output: d: Is a directory (os error 21)`);
     - for a standard-stream name (R35).
D14. `--out /dev/stdout > f`. The destination is `File`, because `--out` was given, so §8.2h does not apply. This is
     unchanged and measured on `b12c9463` (R35): exit 0, and `f`, which was 0644 and held `old`, becomes 0600 and
     holds the six strings. `write_private` writes through the alias, and the target is a stdio alias, so no
     replace line is printed. The world-readable risk that §8.2h guards against does not arise, because the file
     ends at 0600. R35 is a pin.
D15. The mode and atomicity of the write do not change (`write_private`: 0600, temporary file then rename).

**Q1 (ruled by the coordinator 2026-12-10: option B).** Ruled (B) by the coordinator 2026-12-10 (provisional, Brian's
morning list). §6j J8 ('`-` is never the same file as an output') applies to `mt encode`, for every stdin form (`-`,
`--in -`, stdin by default), as in mk D10, md and ms. `mt repair` keeps its §8.2i refusal when `--out` is the same
file as its stdin (SPEC_mt decision 1f, Brian 2026-11-28: the typed record of the damaged plates is the evidence if a
correction was wrong). This is logged as a §6j J8 exception beside `ms hashlock --random` (§3.3). D17 below.

D17. `encode` only, at its `same_file_guard` call (cli.rs:950), after D8. When `args.out` is `Some(p)`,
     `input_endpoint(…)` is `Some(Endpoint::Stdin)` and `stdio_alias_of(p)` is `None`, the input passed is `None`.
     Otherwise it is unchanged. `same_file_guard` itself does not change: `repair::run` (repair.rs:276), `decode` and
     `inspect` keep today's comparison. So the following stay refused, exit 8: `--out /dev/stdin < t.hex` (R53),
     `--in t.hex --out t.hex` (R52), `mt encode < t.hex >> t.hex` and `--out - < t.hex >> t.hex` (D8 makes it
     stdout). Code:

         let input = input_endpoint(args.r#in.as_deref(), argv_material.is_some(), args.stdin_dash.is_some());
         let input = match (args.out.as_deref(), input) { (Some(p), Some(mnemonic_io_lib::write::Endpoint::Stdin)) if stdio_alias_of(p).is_none() => None, (_, i) => i };

     The successful write then prints `mt: replaced t.hex` (D11). stdin has been read to its end before
     `write_private` (`encode`'s `(None, None)` arm, cli.rs:969, reads with `read_to_end`; the write is at
     cli.rs:1459), and the write goes to a temporary file and is then renamed, so the input is never truncated while
     it is read.

     The repair refusal is pinned by Q57-Q59 (`--out F < F`, `- --out F`, `--in - --out F`; each exit 8, the §8.2i
     line, the file unchanged), because `same_file_guard` is shared (`decode`, `inspect`, `encode`, `repair::run`) and a
     change placed inside it would drop `mt repair`'s refusal with no test red.

### J9 an unreadable file is named by its flag

D16. The refusals for a file that cannot be opened name it by its flag and never print the path. Section, mechanism,
     remedy, purge block (`with_purge_if`) and exit code (32) are unchanged:
     - `read_input_bytes_from` (1885), used by `decode`, `verify`, `inspect` and `repair`: verdict `cannot read the
       --in file` (R61, R64, R66);
     - `read_encode_file` (851): verdict `cannot read the --in file` (R62);
     - `verify`'s `--transaction` read (about 2540): verdict `cannot read the --transaction file` (R63).

     A dense value gets the same text (R65: `cannot read the --in file`, where today it is `cannot read the --in
     value (argument 3, 40 characters)`). The §8.2f argument warning above it already names the value by position,
     and the purge block rule is unchanged.

     R61, verbatim:

         mt decode: REFUSED — §1.1e, cannot read the --in file

           The file could not be opened: No such file or directory (os error
           2).

## 3. Changes

### 3.1 Code (`crates/mt-cli/src`, lines at b12c9463)

- New module, the builder names it (for example `stdio_contract.rs`). It holds:
  - the D1 ordinals;
  - `shell_word(path) -> Option<String>` (D12; `None` is the placeholder);
  - `stdio_alias_of`, with its helpers `spelled_alias` and `alias_fd`, copied from mnemonic-io-lib 0.1.5
    `src/write.rs` lines 160-237 because they are private there;
  - the D5 hint `stdin_hint(what, flag)`, which prints only when stdin is a terminal.
- `cli.rs`:
  - the hidden positional in `ReadArgs` (117), `EncodeArgs` (288) and `RepairArgs` (344) takes `-` repeatedly (D1);
  - `main` (592) works out the positional ordinals of each `-` word from the raw `argv` and gives them to the verb
    (D1);
  - `stdin_once_guard` (new, D1-D3), called at 2311/2488/2814/934 after `in_with_dash_guard`, and in `repair()`
    (804) before `run` (D3);
  - the `in_with_dash_guard` call sites pass `has_in` = `--in` names a path (D3). Its doc comment at 3392 changes:
    `--in - -` is now D1's;
  - `encode` (923) and `repair()` (804): `--out -` -> `None` (D8);
  - `encode`'s `same_file_guard` call (950): D17's input filter. `validate.rs` `same_file_guard` does not change.
  - `read_input_bytes` (1854) and the `--transaction -` read: the D5 hint;
  - `read_encode_file` (851), `read_input_bytes_from` (1885) and the `--transaction` file read (about 2540): D16's
    verdicts;
  - `write_out_file_to` (1516): D11-D13, the replace line before `redirected_output_warning`.
- `repair.rs`: no change. Its `write_out_file_to` call (348) gets D11 through the shared function.
- `tests/refusals.toml` and `scripts/check-refusal-coverage.sh`: see §6.

### 3.2 Help text (`mt encode --help`, `mt repair --help`; lines at b12c9463)

- `cli.rs:178`, old `    /// stdout.` -> new lines:
  `    /// stdout. `--out -` is stdout; a file named `-` is `./-`. Replacing an existing`
  `    /// file prints `mt: replaced PATH` on stderr.`
- `cli.rs:347`, old `    /// instead of stdout. It OVERWRITES, as `encode --out` does.` -> new lines:
  `    /// instead of stdout. It OVERWRITES, as `encode --out` does, and prints`
  `    /// `mt: replaced PATH` on stderr. `--out -` is stdout; a file named `-` is `./-`.`

Each old text matches once in `cli.rs` (`grep -c -F`). No test pins either help text: `grep -rn 'instead of stdout'
crates/mt-cli/tests` is empty.

### 3.3 Spec delta (`design/SPEC_mt_v0_1.md`)

The design files are copies of mnemonic-engrave's (mt `CLAUDE.md`). As in FIX_in_dash_stdin §3.3, the rows below are
applied by hand to mnemonic-engrave `design/SPEC_mt_v0_1.md` in its own change, and by hand to this repo's copy in
this change. Do not copy the file over, because the copies already differ. Each old text matches once in both
copies, counted with `grep -c -F` at mt `b12c9463` and me `1be78b8f`.
- the flag table, `--in`: old "| `--in <path>` | a path, or `-` for stdin; **stdin** when absent | the PSBT or raw
  transaction (§8.2e). A command-line argument is used with a warning, and refused beside `--in` (§8.2f, §10.10) |"
  -> new "| `--in <path>` | a path, or `-` for stdin; **stdin** when absent | the PSBT or raw transaction (§8.2e). A
  command-line argument is used with a warning, and refused beside `--in` (§8.2f, §10.10). Stdin is read at most
  once: two stdin readers in one command (two `-`, `--in -` beside `-`, or `--transaction -` while the strings come
  from stdin) are refused before any read, 64, §10.10 (uniformity spec section 6j J2). At a terminal `decode`,
  `verify` and `inspect` print one stderr line naming what they read before they read stdin (6j J3); `encode` keeps
  its welcome. A file that cannot be read is named `the --in file`, never by its path (6j J9) |"
- the flag table, `--out`: old "| `--out <path>` | a path | `encode` and `repair`: write the artifact to a file
  created 0600, which **overwrites** (§8.2h, uniformity spec section 6b) |" -> new "| `--out <path>` | a path, or
  `-` for stdout | `encode` and `repair`: write the artifact to a file created 0600, which **overwrites**; replacing
  an existing file prints `mt: replaced <path>` on stderr (6j J8). `--out -` is stdout and is judged as stdout is
  (§8.2h); a file named `-` is `./-` (§8.2h, uniformity spec sections 6b, 6j J6) |"
- the flag table, `--transaction`: old "| `--transaction <psbt\|hex>` | on `verify`; a path, or `-` for stdin | §1.1's
  full-txid comparison |" -> new "| `--transaction <psbt\|hex>` | on `verify`; a path, or `-` for stdin | §1.1's
  full-txid comparison. `-` while the strings also come from stdin is refused, 64 (6j J2); a file that cannot be
  read is named `the --transaction file` (6j J9) |"
- §8.2f, the dense-value rule: old "operator typed (`cannot read <--in>`, `--separator …`, the `--out` write" -> new
  "operator typed (`--separator …`, the `mt: replaced` line, the `--out` write"
- §8.2f, the warning paragraph: old "A message that names the same value later (a `cannot read the --in value`" ->
  new "A message that follows from the same value later (a `cannot read the --in file`"

- §8.2i: old "of `decode` and `inspect`; the input is `--in` (else stdin). Same file means the same path, a" -> new
  "of `decode` and `inspect`; the input is `--in` (else stdin). On `encode`, stdin is not compared with an `--out`
  FILE (uniformity spec section 6j J8: `-` is never the same file as an output) unless that FILE names a standard
  stream (`/dev/stdin`, `/dev/fd/N`); `repair` compares it (decision 1f, a 6j J8 exception). Same file means the same
  path, a"
- decision 1f: old "typed from the damaged plates would destroy the record of them;" -> new "typed from the damaged
  plates would destroy the record of them. This holds when the strings come from stdin (`-`, `--in -` or by
  default): `repair` is an exception to uniformity spec section 6j J8, beside `ms hashlock --random`, and `encode` is
  not;"
- me `design/SPEC_constellation_cli_uniformity.md` §6j J8 (me change only; matches once at 1be78b8f): old "  replaced.
  Tests: `cp p.txt s; me sysw pack --in s --out s` exits 8 and `s`" -> new "  replaced. Exception: `mt repair` keeps
  refusing an `--out` that is the same file as the stdin it reads (`-`, `--in -` or by default) with exit 8 (SPEC_mt
  decision 1f): the typed record of the damaged plates is the evidence if a correction was wrong. Tests: `cp p.txt s;
  me sysw pack --in s --out s` exits 8 and `s`" (re-wrap at 76 columns as the file is).

Each §8.2i and decision 1f old text matches once in mt `b12c9463` and me `1be78b8f` (`grep -c -F`).

### 3.4 CHANGELOG (`CHANGELOG.md`, `## mt-cli [Unreleased]`, `### Fixed`, a new first item)

"- **stdin, `--out` and file names follow the constellation script contract** (§6j J2, J3, J6, J8, J9). Two stdin
readers in one command (`mt decode - -`, `mt decode --in - -`, `mt verify --transaction -` with the strings on stdin)
are refused, exit 64, with `… both read stdin, and stdin can be read once`, where clap refused the second `-` or the
transaction read found stdin empty (exit 2). `decode`, `verify` and `inspect` at a terminal first print one line
naming what they read, for example `mt: reading the mt1 strings, one per line, from stdin — end with Ctrl-D. (Or give
it with --in FILE.)`; what is typed stays visible. `mt encode --out -` and `mt repair --out -` are stdout (they wrote
a file named `-`). Replacing an existing `--out` file prints `mt: replaced <FILE>` on stderr. A file that cannot be
read is named `the --in file` or `the --transaction file`, never by its path. `mt encode --out F < F` now replaces `F`
(stdin is never the same file as `--out`); `mt repair` still refuses it."

## 4. Holder-visible changes

| case | today (b12c9463) | after |
|---|---|---|
| two `-` (`decode`, `verify`, `inspect`, `encode`, `repair`) | exit 64, clap `error: unexpected argument N (1 character) found` | exit 64, `<J2s>` (D1, D2) |
| `--in - -` (`decode`, `encode`, …) | exit 64, `§10.10, --in and `-` name two different inputs` | exit 64, `<J2s>` with `--in and the first positional` |
| `--in FILE - -` | exit 64, clap error | exit 64, the §10.10 two-inputs text (D3) |
| a word that is not `-` after `-` (`mt verify - zz`) | exit 64, `error: unexpected argument N (L characters) found` | exit 64, `error: argument N (L characters) is not a value mt accepts for '[-]...'` and `[possible values: -]`; a lone stray positional also reads `'[-]...'` (was `'[-]'`) |
| `mt encode --out F` with stdin read from `F` (`-`, `--in -` or by default) | exit 8, `§8.2i, --out F is the same file as standard input` | exit 0, `F` replaced (0600), `mt: replaced F` (D17) |
| `verify --transaction -` with the strings on stdin (by default, `--in -` or `-`) | exit 2, `§8.2e, input is not a PSBT or a raw transaction (0 bytes)` | exit 64, `<J2t>` |
| `decode`, `verify`, `inspect` reading stdin at a terminal | silent wait | one stderr line `mt: reading <what> from stdin — end with Ctrl-D. (Or give it with <flag> FILE.)` (D5) |
| `mt encode --out -`, `mt repair --out -` | exit 0, a 0600 file `./-`, stdout empty | stdout, no file (D8) |
| `mt encode --out - > f`, umask 022 | exit 0, a file `./-` | exit 8, §8.2h (D9) |
| `--out` replaces an existing file | silent | stderr `mt: replaced <name>`, right above the `went into` warning (D11-D13) |
| a file that cannot be opened (`--in`, `--transaction`) | `cannot read <path>` or `cannot read the --in value (argument N, L characters)` | `cannot read the --in file` / `cannot read the --transaction file` (D16) |
| `mt encode --out`, `mt repair --out` help | as at b12c9463 | §3.2 |

Exit codes:
- 2 to 64 for `verify --transaction -` with the strings on stdin (R8-R10).
- 0 to 8 for `--out -` into a world-readable stdout file (R31).
- 8 to 0 for `mt encode --out F` reading `F` on stdin (Q55, Q56); `mt repair` keeps 8 (Q57-Q59).
- 64 stays 64 for two `-` and `--in - -`; the text changes.

No other exit code changes.

## 5. RED rows

Each row runs under `bash -c` in a fresh empty directory, with stdin `/dev/null` and the base binary first on
PATH. The base binary is `cargo build --locked -p mt-cli` at b12c9463 (`mt 0.4.1`).
- Runner: `ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh
  design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>`. This is mk#57's runner (md#99's) with the tool name
  in its comment changed.
- Rows: `design/FIX_stdio_contract.rows.tsv`, committed here, one row per line as id TAB command.
- R0 prints which binary ran.
- An `O` row is the oracle: today's output that its R row must equal after the fix (stdout, stderr and exit, byte
  for byte).
- A pin passes today and must still pass. Q55 and Q56 are RED rows; Q57-Q59 are pins.
- The pty rows (R20-R24, R26-R29) make their own terminal with util-linux `script(1)` under `timeout`. Their exit
  is 1 when grep counts 0, and the `Session terminated` text on stderr is `script`'s.

Fixtures are public test data (mt1 v1 test vector 0, "even", `design/vectors/mt1_v1_vectors.md`):
- `v0.txt` holds its six mt1 strings, one per line;
- `tx.hex` holds its transaction in hex, mode 0600;
- `S1` is its first string;
- `QQ…` is 40 `q`s, a dense value.

| row | what | today (appendix) | GREEN |
|---|---|---|---|
| R1 | `mt decode - - < v0.txt` (§6j J2 test form) | exit 64, clap `unexpected argument 2 (1 character) found` | exit 64, stdout empty, stderr R1's `<J2s>` text (§2 D2), verbatim |
| R2 | `mt decode --in - -` | exit 64, `§10.10, --in and `-` name two different inputs` | exit 64, `<J2s>` with `--in and the first positional` |
| R3 | `mt verify - -` | exit 64, clap, argument 2 | exit 64, `mt verify: REFUSED — §10.10, the first positional and the second positional …`, `<J2s>` |
| R4 | `mt inspect --offline - -` | exit 64, clap, argument 3 | as R3, `mt inspect` |
| R5 | `mt encode --offline - - < tx.hex` | exit 64, clap, argument 3 | as R3, `mt encode` |
| R6 | `mt encode --offline --in - - < tx.hex` | exit 64, §10.10 two inputs | `mt encode`, `<J2s>` with `--in and the first positional` |
| R7 | `mt repair - -` | exit 64, clap, argument 2, no note | exit 64, stdout empty, stderr `<J2s>` as R1 with `mt repair`, then `note: `mt repair` is deprecated and will be removed in a later release; use `mnemonic repair --mt1`, which reads the same input and exits the same way.` |
| R8 | `mt verify --transaction - < v0.txt` | exit 2, `§8.2e, input is not a PSBT or a raw transaction (0 bytes)` | exit 64, stdout empty, stderr R8's `<J2t>` text (§2 D2), verbatim |
| R9 | `mt verify --in - --transaction -` | exit 2, as R8 | exit 64, `<J2t>` with `--in and --transaction` |
| R10 | `mt verify - --transaction -` | exit 2, as R8 | exit 64, `<J2t>` with `the first positional and --transaction` |
| R11 | `<S1/v0 setup>; mt decode --offline "$S1" - - < v0.txt 2>e.txt; e=$?; grep -c -F 'mt decode: REFUSED — §10.10, the second positional and the third positional both read stdin, and stdin can be read once' e.txt; exit $e` | exit 64, `0` | exit 64, `1` |
| R12 | `mt decode --offline - < v0.txt`, `<J2s>` remedy (pin) | `1` | unchanged |
| R13 | `mt verify --in v0.txt --transaction - < tx.hex`, `<J2t>` remedy (pin) | exit 0, `mt verify: OK …` | unchanged |
| R14 | `mt verify - --transaction tx.hex < v0.txt`, `<J2t>` remedy (pin) | exit 0, `mt verify: OK …` | unchanged |
| R15 | `mt decode --in v0.txt -` (pin) | `mt decode: REFUSED — §10.10, --in and `-` name two different inputs` | unchanged |
| R16 | `mt decode --in v0.txt - -` (D3 order) | `error: unexpected argument 4 (1 character) found` | `mt decode: REFUSED — §10.10, --in and `-` name two different inputs` |
| R17 | `mt verify $(cat v0.txt) --transaction - < tx.hex`: strings on argv, one stdin reader (pin) | `1` (`mt verify: OK`) | unchanged |
| R18 | `mt decode --offline --transaction - - -` (D3 order) | `error: unexpected argument 4 (1 character) found` | `mt decode: REFUSED — §10.10, --transaction has no meaning for `decode`` |
| R19 | `mt repair --in v0.txt - -` (D3, repair) | `error: unexpected argument 4 (1 character) found` | `mt repair: REFUSED — §10.10, --in and `-` name two different inputs` |
| R20 | §6j J3 test form, `mt decode` at a pty | `0` | `1` |
| R21 | `mt decode -` at a pty, exact line | `0` | `1` (`mt: reading the mt1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)`) |
| R22 | `mt verify --in -` at a pty | `0` | `1` (R21's line) |
| R23 | `mt inspect --offline` at a pty | `0` | `1` (`mt: reading the mt1 strings, one per line, or a transaction from stdin — end with Ctrl-D. (Or give it with --in FILE.)`) |
| R24 | `mt verify --in v0.txt --transaction -` at a pty | `0` | `1` (`mt: reading the transaction from stdin — end with Ctrl-D. (Or give it with --transaction FILE.)`) |
| R24b | `mt verify --in v0.txt --transaction -` at a pty, grep `reading the mt1 strings` (pin; D5 negative half) | `0` | unchanged |
| R24c | `mt decode --in v0.txt` at a pty, grep `from stdin` (pin; D5 negative half) | `0` | unchanged |
| R24d | `mt verify <the strings on argv> --transaction -` at a pty, grep `reading the mt1 strings` (pin; D5 negative half) | `0` | unchanged |
| R25 | `mt decode --offline < v0.txt`, grep `from stdin` (pin) | `0` | `0` |
| R26 | a typed mt1 string at a pty is shown (pin, ruling 3) | `1` | `1` |
| R27 | `mt decode - -` at a pty | `0` | `1` (the J2 headline only; no hint) |
| R28 | `mt encode --offline` at a pty: the welcome, no J3 line (pin, D7) | `1` | `1` |
| R29 | `mt repair` at a pty: no hint (pin, D6) | `0` | `0` |
| R30 | `mt encode --offline --in tx.hex --out - \| cat` | exit 0, stdout empty, `a file ./- exists` | = O30 |
| R31 | `--out - > f` under umask 022 | exit 0, `0`, `a file ./- exists` | exit 8, stdout `1`, no file |
| R32 | `--out ./-` (pin) | exit 0, `a file ./- exists` | unchanged |
| R33 | `mt repair --out - < v0.txt \| cat` | exit 0, stdout empty, `a file ./- exists` | = O33 |
| R34 | `mt encode --json --out -` (pin, D10) | exit 64, `--json has no meaning for `encode`` | unchanged |
| R35 | `--out /dev/stdout > f`, `f` 0644 `old` (pin, D14) | exit 0, `0`, `600`, `6` | unchanged |
| R40 | §6j J8 test form, `grep -c '^mt: replaced r.txt$'` | `0` | `1` |
| R41 | `--out r.txt` over `old`: the line above the `went into` warning, then `grep -c '' r.txt` | a blank line, `WARNING: the strings went into r.txt — and they are BEARER, exactly like the plate.`, `6` | `mt: replaced r.txt`, the same `WARNING` line, `6` |
| R42 | a new file, `grep -c replaced` (pin) | `0` | `0` |
| R43 | `--out 'a b.txt'` | `no replace line` | `mt: replaced 'a b.txt'` |
| R44 | `--out=-r.txt` | `no replace line` | `mt: replaced ./-r.txt` |
| R45 | a tab in the name | `no replace line` | `mt: replaced the --out file` |
| R46 | `--out l.txt`, `l.txt` a symlink | `l.txt is still a link` | `mt: replaced l.txt`, `l.txt is still a link` |
| R47 | `--out QQ…` (dense) | `no replace line` | `mt: replaced the --out value (argument 6, 40 characters)` |
| R48 | `mt repair --out r.txt` over `old` | the `WARNING` line, the note | `mt: replaced r.txt`, the `WARNING` line, the note |
| R49 | `--out d`, a directory (pin) | `mt: cannot write the output: d: Is a directory (os error 21)` | unchanged |
| R51 | an existing regular file under `/dev/shm`, `grep -c '^mt: replaced /dev/shm/mt-stdio-r51-'` | `0` | `1` |
| R52 | `--in t.hex --out t.hex` (pin) | `mt encode: REFUSED — §8.2i, --out t.hex is the same file as --in t.hex`, `1` | unchanged |
| R53 | `--out /dev/stdin < tx.hex` (pin) | `mt encode: REFUSED — §8.2i, --out /dev/stdin is the same file as standard input` | unchanged |
| R54 | `mt decode < v0.txt >> v0.txt` (pin, X2) | `mt decode: REFUSED — §8.2i, standard output is the same file as standard input` | unchanged |
| Q55 | `<TX>; cp tx.hex t.hex; mt encode --offline --in - --out t.hex < t.hex 2>e.txt; e=$?; grep -c '^mt: replaced t.hex$' e.txt; head -c 4 t.hex; echo; exit $e` (`<TX>` is the tx.hex setup, `printf … > tx.hex; chmod 600 tx.hex`) | exit 8, `0`, `0200` | exit 0, `1`, `mt1p` (D17) |
| Q56 | Q55 without `--in -` (stdin by default) | exit 8, `0`, `0200` | exit 0, `1`, `mt1p` (D17) |
| Q57 | `<V0>; cp v0.txt ty.txt; printf '\n' >> ty.txt; cp ty.txt ty.orig; mt repair --out ty.txt < ty.txt 2>e.txt; e=$?; head -1 e.txt; cmp -s ty.txt ty.orig && echo unchanged; exit $e` (`<V0>` is the v0.txt setup; the trailing blank line makes repair's output differ from its input, so a replaced file would not compare equal) (pin) | exit 8, `mt repair: REFUSED — §8.2i, --out ty.txt is the same file as standard input`, `unchanged` | unchanged |
| Q58 | Q57 with `mt repair - --out ty.txt` (pin) | as Q57 | unchanged |
| Q59 | Q57 with `mt repair --in - --out ty.txt` (pin) | as Q57 | unchanged |
| R60 | §6j J9 test form, `mt decode --in /nonexistent 2>&1 \| grep -c /nonexistent` | `1` | `0` |
| R61 | `mt decode --in /nonexistent` | exit 32, `mt decode: REFUSED — §1.1e, cannot read /nonexistent` | exit 32, R61's text (§2 D16), verbatim |
| R62 | `mt encode --in /nonexistent` | exit 32, `mt encode: REFUSED — §8.2e, cannot read /nonexistent` | exit 32, `mt encode: REFUSED — §8.2e, cannot read the --in file`, the mechanism unchanged |
| R63 | `mt verify --in v0.txt --transaction /nonexistent` | exit 32, `mt verify: REFUSED — §1.1, cannot read /nonexistent` | exit 32, `mt verify: REFUSED — §1.1, cannot read the --transaction file`, blank, `  No such file or directory (os error 2)` |
| R64 | `verify`, `inspect`, `repair` `--in /nonexistent`, first lines | `… §1.1e, cannot read /nonexistent` ×3 | `mt verify: REFUSED — §1.1e, cannot read the --in file`, the same for `mt inspect` and `mt repair` |
| R65 | `mt decode --in QQ…` (dense), counts of `cannot read the --in file` and `cannot read the --in value` | `0`, `1` | `1`, `0` |
| R66 | `mt decode --in ./-` | `mt decode: REFUSED — §1.1e, cannot read ./-` | `mt decode: REFUSED — §1.1e, cannot read the --in file` |

Counts, all run on the base binary (appendix): 64 rows, made up of R0, 41 RED rows, 20 pins, 2 oracles and no waiting rows.
- RED: R1-R11, R16, R18, R19, R20-R24, R27, R30, R31, R33, Q55, Q56, R40, R41, R43-R48, R51, R60-R66.
- Pins: R12-R15, R17, R24b-R24d, R25, R26, R28, R29, R32, R34, R35, R42, R49, R52-R54, Q57-Q59.
- Oracles: O30, O33.

## 6. Tests

A new file, `crates/mt-cli/tests/stdio_contract.rs`, has one test per R row (R1-R66), named exactly
`stdio_r<N>_<what>`:
- J2:
  - `stdio_r1_decode_dash_dash_refused`, `stdio_r2_in_dash_and_dash_refused`, `stdio_r3_verify_dash_dash_refused`,
    `stdio_r4_inspect_dash_dash_refused`, `stdio_r5_encode_dash_dash_refused`,
    `stdio_r6_encode_in_dash_and_dash_refused`, `stdio_r7_repair_dash_dash_refused`;
  - `stdio_r8_transaction_dash_with_default_stdin_refused`, `stdio_r9_in_dash_and_transaction_dash_refused`,
    `stdio_r10_dash_and_transaction_dash_refused`, `stdio_r11_dash_places_counted_among_positionals`;
  - `stdio_r12_remedy_single_dash_reads_stdin`, `stdio_r13_remedy_in_file_and_transaction_dash`,
    `stdio_r14_remedy_dash_and_transaction_file`, `stdio_r15_in_file_and_dash_still_two_inputs`,
    `stdio_r16_in_file_before_j2`, `stdio_r17_argv_strings_and_transaction_dash_run`,
    `stdio_r18_transaction_unsupported_before_j2`, `stdio_r19_repair_in_file_and_dash_dash_two_inputs`.
- J3: `stdio_r20_tty_hint_spec_row`, `stdio_r21_tty_hint_decode`, `stdio_r22_tty_hint_verify_in_dash`,
  `stdio_r23_tty_hint_inspect`, `stdio_r24_tty_hint_transaction_dash`,
  `stdio_r24b_tty_no_strings_hint_with_in_file`, `stdio_r24c_tty_no_stdin_hint_decode_with_in_file`,
  `stdio_r24d_tty_no_strings_hint_with_argv_strings`, `stdio_r25_no_hint_off_a_terminal`,
  `stdio_r26_typed_mt1_is_shown`, `stdio_r27_dash_dash_refused_before_hint`, `stdio_r28_encode_welcome_kept`,
  `stdio_r29_repair_no_hint`.
- J6: `stdio_r30_out_dash_is_stdout`, `stdio_r31_out_dash_world_readable_refused`,
  `stdio_r32_dot_slash_dash_is_a_file`, `stdio_r33_repair_out_dash_is_stdout`, `stdio_r34_encode_json_out_dash_refused`,
  `stdio_r35_out_dev_stdout_redirect_pin`.
- J8: `stdio_r40_replaced_line_spec_row`, `stdio_r41_replaced_line_above_bearer_warning`,
  `stdio_r42_no_replaced_line_for_a_new_file`, `stdio_r43_replaced_path_single_quoted`,
  `stdio_r44_replaced_leading_dash_gets_dot_slash`, `stdio_r45_replaced_unprintable_path_named_by_flag`,
  `stdio_r46_replaced_symlink_named_as_given`, `stdio_r47_replaced_dense_path_named_by_position`,
  `stdio_r48_repair_replaced_line`, `stdio_r49_no_replaced_line_on_a_failed_write`,
  `stdio_r51_replaced_line_for_a_regular_file_under_dev_shm`, `stdio_r52_in_equals_out_still_refused`,
  `stdio_r53_out_dev_stdin_still_refused`, `stdio_r54_stdout_same_as_stdin_still_refused`.
- J9: `stdio_r60_cannot_read_spec_row`, `stdio_r61_decode_cannot_read_the_in_file`,
  `stdio_r62_encode_cannot_read_the_in_file`, `stdio_r63_verify_cannot_read_the_transaction_file`,
  `stdio_r64_verify_inspect_repair_cannot_read_the_in_file`, `stdio_r65_dense_in_named_by_flag`,
  `stdio_r66_dot_slash_dash_cannot_read_the_in_file`.

The Q rows get tests in the same file, each running its row as the R tests do:
`stdio_q55_encode_in_dash_out_equals_stdin_replaced`, `stdio_q56_encode_out_equals_stdin_replaced`,
`stdio_q57_repair_out_equals_stdin_still_refused`, `stdio_q58_repair_dash_out_equals_stdin_still_refused` and
`stdio_q59_repair_in_dash_out_equals_stdin_still_refused`. The three repair tests assert `Some(REFUSED)` and get
`tests/refusals.toml` entries (`spec = "§8.2i"`, `check = "src/validate.rs::same_file_guard"`, `class = "REFUSED"`).
Neutering the guard lets repair write and turns them red, so they are refusal tests, not EXEMPT.

How each test runs:
- It runs its row's command as printed in the rows file, through `bash -c` in a fresh temporary directory, with
  `env!("CARGO_BIN_EXE_mt")`'s directory first on PATH, as `in_dash_stdin.rs` does. It asserts the GREEN column.
- An R test with an O row runs the O form in the same test and asserts equal stdout, stderr and exit.
- Exit codes are compared with the named classes (`USAGE`, `REFUSED`, `IO`), never `Some(<n>)`, because
  `check-refusal-coverage.sh` refuses a numeric compare in a listed test.

Refusal coverage (`scripts/check-refusal-coverage.sh`, `scripts/mutate-refusals.sh`):
- New `tests/refusals.toml` entries, with `spec = "§10.10"`, `check = "src/cli.rs::stdin_once_guard"` and
  `class = "USAGE"`, for `stdio_r1` to `stdio_r11` and for the two changed tests `in_dash_r7_…` and `in_dash_r10_…`
  below. Each one fails when the guard is neutered (one stdin read, a clap-free run or the §8.2e text).
  `stdio_r27` is not listed, because a neutered guard still prints one matching line (the J3 hint).
- `in_dash_r7_in_dash_and_dash_still_refused` and `in_dash_r10_transaction_dash_after_stdin_strings_refused` leave
  `EXEMPT` (they now test the new guard).
- New `EXEMPT` entries, with the reason "pins or re-words an existing refusal (FIX_stdio_contract); adds no guard",
  for each new test whose body holds `REFUSED — §` and is not listed above: `stdio_r15`, `stdio_r16`, `stdio_r18`,
  `stdio_r19`, `stdio_r31`, `stdio_r34`, `stdio_r52`, `stdio_r53`, `stdio_r54` and `stdio_r61` to `stdio_r66` (full
  names as above).

Unit tests, in the new module's `tests`:
- `shell_word_quotes_and_prefixes`: `r.txt`, `-r.txt` -> `./-r.txt`, `a b.txt` -> `'a b.txt'`, `it's` ->
  `'it'\''s'`.
- `shell_word_placeholder_for_unprintable_paths`: a tab, a newline, ESC, DEL and a backslash each give `None`.
- `stdin_ordinals`: 1 -> `first`, 10 -> `tenth`, 11 -> `11th`, 12 -> `12th`, 13 -> `13th`, 21 -> `21st`, 22 ->
  `22nd`, 23 -> `23rd`, 101 -> `101st`, 111 -> `111th`.
- `stdio_alias_matches_io_lib` (unix): `/dev/stdin`, `/dev/fd/0`, `/proc/self/fd/1` and `/dev/stdout` are aliases,
  while `/dev/shm/x` and `r.txt` are not. The `/proc/self/fd/1` assertion is `#[cfg(target_os = "linux")]`.
- `replaced_line_prefix_follows_surface` (in `cli.rs`'s tests, on `write_out_file_to` with a `Vec<u8>` stderr): over
  an existing file, surface `mt encode` gives a line that starts `mt: replaced `, and surface `mnemonic repair` gives
  a line that starts `mnemonic: replaced `. It asserts only the prefixes: under a long TMPDIR an absolute tempdir
  path is a dense value, which D12 names by position, so the test must not expect the path. A new file gives no
  `replaced` line.

Platform gates:
- The whole file `stdio_contract.rs` is `#![cfg(unix)]`, as `bh1119_mt_output_writes.rs` and `in_dash_stdin.rs`
  are. No row runs on Windows: io-lib does not detect a redirected stdin or stdout there, and the `(os error 2)` and
  `(os error 21)` texts are Unix errnos.
- No row, test or runner line counts with `wc -l`; the rows use `grep -c ''`.
- `#[cfg(target_os = "linux")]`:
  - the pty rows R20-R29 (util-linux `script -qfec`). They fail, not skip, when `script` is missing; the gate's
    `shells` extra checks `/usr/bin/script`;
  - R35 (`stat -c`, `/dev/stdout`);
  - R51 (`/dev/shm`);
  - R53 (`/dev/stdin`), until `[mt-out-stream-alias-macos]` is fixed.
- Which rows run where:
  - Linux: every row and every unit test.
  - macOS: every row except R20-R29, R35, R51 and R53. Every unit test runs, except the `/proc/self/fd/1`
    assertion.
  - Windows: none.

Tests that change. These were found by grep of `crates/mt-cli/tests` for `- -`, `"-", "-"`, `unexpected argument`,
`--transaction -`, `name two different inputs`, `cannot read`, `went into` and `OVERWRITES`:
- `in_dash_stdin.rs:122` `in_dash_r7_in_dash_and_dash_still_refused` (`mt decode --offline --in - -`). Today it
  asserts exit 64 and a stderr starting `mt decode: REFUSED — §10.10, --in and `-` name two different inputs`. It
  becomes: exit `USAGE`, stderr starting `mt decode: REFUSED — §10.10, --in and the first positional both read
  stdin, and stdin can be read once` and containing `Give `-` once.`.
- `in_dash_stdin.rs:162` `in_dash_r10_transaction_dash_after_stdin_strings_refused` (`mt verify --transaction -`
  with the strings on stdin). Today it asserts that the output equals `--transaction /dev/null` (exit 2, §8.2e). It
  becomes: exit `USAGE`, stdout empty, and stderr equal to R8's `<J2t>` text. Its `/dev/null` oracle is dropped.
- `verdict_notice.rs:312` `bh1119_mt_g_verify_missing_transaction_prints_no_ok`: the first line becomes `mt verify:
  REFUSED — §1.1, cannot read the --transaction file`.
- `refusals.rs` `unclassified_bearer_flag_values_are_never_echoed`: for `--in` and `--transaction`, the position wording becomes D16's `cannot read the --in file` / `cannot read the --transaction file`; keep the no-echo assertions.
- `refusals.rs:2350` `values_that_are_not_an_mt1_chunk_are_not_refused_as_one`: the three `cannot read` shows (2382,
  2409, 2421) each become `cannot read the --in file`. The `went into the --out value …` show (2431) stays.
- `argv_accept_warn.rs:405` `mt_argv_aw_12_in_value_used_and_warned`: `cannot read the --in value (argument 4, 87
  characters)` becomes `cannot read the --in file`. The `PURGE` count (1) and `assert_no_echo` stay.
- `argv_accept_warn.rs:869` `mt_argv_aw_28_verify_transaction_value_warns_with_verify_channel`: `mt verify: REFUSED —
  §1.1, cannot read the --transaction value (argument 5, 444 characters)` becomes `mt verify: REFUSED — §1.1,
  cannot read the --transaction file`.
- `refusals.rs:2567` in `clap_never_prints_an_argv_value` (`mt verify - <"xyzzo" x 8>`): today
  `starts_with("error: unexpected argument 3 (40 characters) found")`. It becomes `starts_with("error: argument 3 (40
  characters) is not a value mt accepts for '[-]...'")`. The other three conjuncts stay: no `xyzzo`, `TO PURGE WHAT
  ALREADY LEAKED`, `mt verify`. The `Vec` positional takes every later positional, so clap judges the word against
  `value_parser = ["-"]` (D1). The builder runs `grep -rn "'\[-\]'" crates/mt-cli/tests` and lists every hit; on
  b12c9463 this finds only comments (refusals.rs:385, 472, 2270).
- `bh1119_mt_output_writes.rs:615` `bh1119_mt_i4_encode_out_equals_stdin_refused` becomes
  `bh1119_mt_i4_encode_out_equals_stdin_replaced`. It asserts exit `OK`, stderr containing `mt: replaced `, and that
  the file now begins `mt1` (it no longer equals `even_hex()`). Its `refusals.toml` entry (refusals.toml:680-684) is
  deleted: it no longer proves a refusal, and `mutate-refusals.sh` would report it as surviving. `repair.rs` and
  `lib_repair.rs` have no stdin same-file rows (`grep -n 'standard input\|same file'` finds only a doc comment at
  lib_repair.rs:125); Q57-Q59 are the first.

These stay:
- `arg_intake.rs:297-321` `bh1119_mt_i12_*_refuses_in_with_dash` (`--in FILE -`, still §10.10, D3);
- `in_dash_stdin.rs` r6 and r12 (`--in s.txt --transaction -`, one stdin reader);
- `bh1119_mt_output_writes.rs:520` `bh1119_mt_c3_successful_replacement_writes_0600_and_says_so`, which asserts
  `contains("went into")`, mode and bytes (it gains the replace line);
- `repair.rs:852` `repair_out_writes_0600_and_overwrites` and `encode.rs:571`
  `out_tightens_a_pre_existing_world_readable_target_to_0600`, which do not assert stderr lines;
- the §8.2i path rows of `bh1119_mt_output_writes.rs` and `repair_r0_output_onto_its_own_input_is_refused`
  (`--in p --out p`).

The builder runs the full suite on GREEN. Its report lists any other test whose pinned stderr gains a D5 or D11
line, with the diff of its expectation. None is known.

## 7. Manual lockstep

This goes in a separate mnemonic-toolkit PR, in `docs/manual/src/40-cli-reference/47-mt.md`. Lines are at tk
`a399b9f5`, and each old text matches once (`grep -c -F` = 1, run at `a399b9f5`). The file is the same at tk
origin/master `471fe0ed`.
- line 34 (Conventions, Input), old "one per line, whitespace inside a line stripped |" -> new "one per line,
  whitespace inside a line stripped. Stdin is read at most once: two `-`, `--in -` beside `-`, or `--transaction -`
  while the strings come from stdin is refused before anything is read (exit `64`, `… both read stdin, and stdin can
  be read once`). At a terminal, `decode`, `verify` and `inspect` first print one line on stderr naming what they
  read, for example `mt: reading the mt1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in
  FILE.)`; what you type is shown. A file that cannot be read is named by its flag (`cannot read the --in file`,
  `cannot read the --transaction file`), never by its path |"
- line 37 (Conventions, Output files), old "`--out <PATH>` creates the file owner-only (`0600`) and overwrites it." ->
  new "`--out <PATH>` creates the file owner-only (`0600`) and overwrites it; replacing an existing file prints `mt:
  replaced <PATH>` on stderr. `--out -` is stdout, with stdout's checks; a file named `-` is `./-`."
- line 84 (`mt encode` flags, `--out`), old "instead of stdout. It overwrites an existing file |" -> new "instead of
  stdout. It overwrites an existing file and prints `mt: replaced <PATH>` on stderr. `--out -` is stdout; a file
  named `-` is `./-`. Stdin is never the same file as `--out` (a stream name such as `/dev/stdin` is still
  refused): `mt encode --out t.hex < t.hex` replaces `t.hex`, and `--in t.hex --out t.hex` is refused (`8`) |"
- line 354 (`mt repair` flags, `--out`), old "instead of stdout. It OVERWRITES, as `encode --out` does |" -> new
  "instead of stdout. It OVERWRITES, as `encode --out` does, and prints `mt: replaced <PATH>` on stderr. `--out -` is
  stdout; a file named `-` is `./-` |"
- line 375 (exit codes of `mt repair`), old "| `64` | usage: a flag `repair` does not take, a separator mt cannot read
  back |" -> new "| `64` | usage: a flag `repair` does not take, a separator mt cannot read back, two `-` (stdin is
  read once) |"

- lines 330-332 (the danger box), old "write over its own input for the same reason: the typed record of the" -> new
  "write over its own input, whether named with `--in` or read from stdin, for the same reason: the typed record of
  the" (re-wrap the paragraph). Line 363 stays as it is: repair still refuses.

## 8. Records

WORDING_REVIEW, to log (all mt):
- W1: the J2 texts in mt's `Refusal` form: section `§10.10`, the verdict `<A> and <B> both read stdin, and stdin can
  be read once`, the `<J2s>` and `<J2t>` mechanisms and remedies (D2), and the place names. These are `--in`,
  `--transaction`, `the first positional` … (ordinals as md and mk) and §6j's `the input (stdin, as none is named)`.
  §6j's remedy is replaced by two followable remedies. Also the clap wording `argument N (L characters) is not a
  value mt accepts for '[-]...'` with `[possible values: -]` for a word that is not `-` after `-`, and `'[-]...'` for
  a lone stray positional (D1).
- W2: the D5 `<what>` words (`the mt1 strings, one per line,`, `the mt1 strings, one per line, or a transaction`,
  `the transaction`) and their flags.
- W3: D11/D12's `mt: replaced <name>`, its placeholder `mt: replaced the --out file`, and the dense form `mt: replaced
  the --out value (argument N, L characters)`.
- W4: D16's verdicts `cannot read the --in file` and `cannot read the --transaction file`, also for a dense value.
- W5: D13's placement. The line is right after the write, above the `went into` warning, so after mt's report and
  legend. §6j J8 says "before the verb's own success lines".
- W6: D3's order. `in_with_dash_guard` (`--in FILE` with `-`) comes before J2, so `--in FILE - -` keeps the §10.10
  two-inputs text. On `mt repair`, J2 runs before the library's `separator_guard`, so `mt repair --separator . - -`
  gives J2 where `mt encode --separator . - -` gives the separator refusal (both 64).
- W7: the §3.2 help sentences.
- W8: the §7 manual texts.
- W9: the §3.4 CHANGELOG item.
- W10: D7, `mt encode` keeps its welcome rather than §6j J3's one line. D6, `mt repair` gets no hint.
- W11: D17 and the decision 1f / §6j exception sentences (§3.3).

FOLLOWUPS lines, listed for direct push to mt `design/FOLLOWUPS.md` after merge (none in this PR):
- `- [mt-stdin-twice-clap-error] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=mt :: mt decode/verify/inspect/encode/repair - - exited 64 with clap's unexpected argument, --in - - with the §10.10 two-inputs text, and verify --transaction - with the strings on stdin failed at 2; all refused at 64 with the §6j J2 text (2026-12-10: fixed).`
- `- [mt-read-verbs-silent-tty-wait] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=mt :: mt decode, verify and inspect print the §6j J3 line before a stdin read at a terminal; the constellation item stays open for the other tools (2026-12-10: fixed).`
- `- [mt-out-dash-is-file] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=mt :: mt encode --out - and mt repair --out - are stdout, judged by §8.2h as stdout is (§6j J6); the constellation item stays open for the other tools (2026-12-10: fixed).`
- `- [mt-out-replace-notice] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=mt :: mt encode/repair --out print mt: replaced <path> when they replace a file (§6j J8); encode drops stdin from the --out same-file check; repair keeps it (decision 1f, §6j exception) (2026-12-10: fixed).`
- `- [mt-cannot-read-prints-path] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=mt :: an unreadable --in or --transaction file is named the --in file / the --transaction file, never by its path (§6j J9) (2026-12-10: fixed).`
- `- [mt-stdio-j9-out-paths] status=open grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=mt :: §6j J9 is not applied to the --out write failure, the §8.2i same-file refusals or the file-mode warning; they still print the path through shown_path.`
- `- [mt-stdio-repair-no-tty-hint] status=open grade=M kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md#d6 repo=mt :: mt repair (hidden, deprecated) prints no §6j J3 line at a terminal; its reader is the library mnemonic repair --mt1 shares, so tk's J3 work owns it.`
- `- [mt-encode-welcome-not-j3-text] status=open grade=N kind=ux owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md#d7 repo=mt :: mt encode's terminal welcome (mt encode: reading a transaction from stdin. …) is kept in place of the §6j J3 one-line text.`
- `- [mt-stdio-tk-pin-bump-inherits] status=open grade=M kind=docs owner=none filed=2026-12-10 src=design/FIX_stdio_contract.md repo=tk :: when tk's mt-cli pin moves past FIX_stdio_contract, mnemonic repair --mt1 prints mnemonic: replaced <path> and cannot read the --in file (shared library); tk's tests and manual move with that bump, and its --out - still writes ./- (tk's J6).`

Lines proposed by the review (coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md), also for direct push after merge:
- `- [mt-stdio-unit-test-dense-tmpdir] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md#m-1 repo=mt :: FIX_stdio_contract's replaced_line_prefix_follows_surface uses an absolute tempdir path, which is a dense value under a long TMPDIR and is then named by position, so the test must assert only the prefix.`
- `- [mt-repair-j2-before-separator] status=open grade=N kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md#n-1 repo=mt :: mt repair runs the J2 stdin-once check before the library's separator check, while the other verbs run their usage checks first; not logged with W6.`
- `- [mt-in-file-dash-dash-remedy] status=open grade=N kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md#n-2 repo=mt :: The §10.10 remedy "Drop `-` to read the file" given for --in FILE - - repeats the refusal if only one `-` is dropped.`
- `- [mt-manual-exit-codes-stale] status=open grade=M kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-fixdoc-mt-stdio-1210.md#design-concern repo=tk :: 47-mt.md "Exit codes" (lines 419-427 at tk 471fe0ed) still lists mt 0.2.0 codes (1 refused, 2 usage, 64 non-UTF-8 only), and lines 173 and 262 say decode/inspect refuse --transaction with exit 1; it is 64.`

SECRET lines:
SECRET none. There is no change to secret handling:
- mt reads no seed or passphrase.
- D5 prints a fixed line and leaves the terminal as it is, per the 2026-12-09 ruling; no new discard on any read.
- D1-D3 print flag names and ordinals only, never argument text.
- D11-D12 print a path the holder typed, on a success line only, as §6j J9 allows; a dense value is named by
  position, as mt's §8.2f rule requires.
- D16 removes a path from an error line and keeps the purge block.

## 9. Gate

The repo's full gate on the GREEN head is coordinator `scripts/build-gate.sh` for `[mnemonic-transaction]`. It runs:
- `cargo fmt --check`;
- `cargo clippy --all-targets --locked -- -D warnings`;
- `cargo nextest run --locked`;
- the extras: build, shells, refusal-coverage (`./scripts/check-refusal-coverage.sh`), refusal-mutation
  (`./scripts/mutate-refusals.sh`) and journeys (`./scripts/journeys.sh`).

A `gate-receipt.sh check` exit 0 on that head also counts.

Then the 64 rows are re-run on the GREEN binary with `ROWTMP=/scratch/cache/tmp/<your dir>/rows bash
design/FIX_stdio_contract.run-rows.sh design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>`. Each R row
must match its GREEN column; an R row with an O row must equal it byte for byte; pins stay unchanged (Q57-Q59 included).
Q55 and Q56 match their GREEN column (D17).

## Appendix: RED run at b12c9463 (verbatim runner output; each stream capped at 12 lines)

### R0
$ command -v mt; mt --version
exit=0
--- stdout
/scratch/cache/fix-stdio-mt-1210/wt/target/debug/mt
mt 0.4.1
--- stderr
### R1
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt decode - - < v0.txt
exit=64
--- stdout
--- stderr
error: unexpected argument 2 (1 character) found

For more information, try '--help'.
### R2
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt decode --in - - < v0.txt
exit=64
--- stdout
--- stderr
mt decode: REFUSED — §10.10, --in and `-` name two different inputs

  `--in` names a file and `-` names standard input, and mt reads
  exactly one input. Picking either one silently could give you the
  answer for the input you did not mean, at exit 0.
  
  mt refuses rather than choosing for you.

  Drop `-` to read the file, or drop `--in` to read standard input.
### R3
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt verify - - < v0.txt
exit=64
--- stdout
--- stderr
error: unexpected argument 2 (1 character) found

For more information, try '--help'.
### R4
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt inspect --offline - - < v0.txt
exit=64
--- stdout
--- stderr
error: unexpected argument 3 (1 character) found

For more information, try '--help'.
### R5
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt encode --offline - - < tx.hex
exit=64
--- stdout
--- stderr
error: unexpected argument 3 (1 character) found

For more information, try '--help'.
### R6
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt encode --offline --in - - < tx.hex
exit=64
--- stdout
--- stderr
mt encode: REFUSED — §10.10, --in and `-` name two different inputs

  `--in` names a file and `-` names standard input, and mt reads
  exactly one input. Picking either one silently could give you the
  answer for the input you did not mean, at exit 0.
  
  mt refuses rather than choosing for you.

  Drop `-` to read the file, or drop `--in` to read standard input.
### R7
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt repair - - < v0.txt
exit=64
--- stdout
--- stderr
error: unexpected argument 2 (1 character) found

For more information, try '--help'.
### R8
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt verify --transaction - < v0.txt
exit=2
--- stdout
--- stderr
mt verify: REFUSED — §8.2e, input is not a PSBT or a raw transaction (0 bytes)

  mt accepts a binary PSBT (magic `psbt\xff`), a base64 PSBT
  (beginning `cHNidP`), or a raw signed transaction as hex. This input
  begins and matches none of them.

  Check the file is the one you meant, and pass it with --in.
### R9
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt verify --in - --transaction - < v0.txt
exit=2
--- stdout
--- stderr
mt verify: REFUSED — §8.2e, input is not a PSBT or a raw transaction (0 bytes)

  mt accepts a binary PSBT (magic `psbt\xff`), a base64 PSBT
  (beginning `cHNidP`), or a raw signed transaction as hex. This input
  begins and matches none of them.

  Check the file is the one you meant, and pass it with --in.
### R10
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt verify - --transaction - < v0.txt
exit=2
--- stdout
--- stderr
mt verify: REFUSED — §8.2e, input is not a PSBT or a raw transaction (0 bytes)

  mt accepts a binary PSBT (magic `psbt\xff`), a base64 PSBT
  (beginning `cHNidP`), or a raw signed transaction as hex. This input
  begins and matches none of them.

  Check the file is the one you meant, and pass it with --in.
### R11
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt decode --offline mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax - - < v0.txt 2>e.txt; e=$?; grep -c -F 'mt decode: REFUSED — §10.10, the second positional and the third positional both read stdin, and stdin can be read once' e.txt; exit $e
exit=64
--- stdout
0
--- stderr
### R12
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; set -o pipefail; mt decode --offline - < v0.txt 2>/dev/null | grep -c '^0200'
exit=0
--- stdout
1
--- stderr
### R13
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt verify --in v0.txt --transaction - < tx.hex
exit=0
--- stdout
--- stderr
mt verify: OK — 6 chunks, set 0x2dcf2, transaction re-derives.
  --transaction matches, on the full txid.
### R14
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt verify - --transaction tx.hex < v0.txt
exit=0
--- stdout
--- stderr
mt verify: OK — 6 chunks, set 0x2dcf2, transaction re-derives.
  --transaction matches, on the full txid.
### R15
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt decode --in v0.txt - 2>&1 | head -1
exit=0
--- stdout
mt decode: REFUSED — §10.10, --in and `-` name two different inputs
--- stderr
### R16
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt decode --in v0.txt - - 2>&1 | head -1
exit=0
--- stdout
error: unexpected argument 4 (1 character) found
--- stderr
### R17
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt verify $(cat v0.txt) --transaction - < tx.hex 2>&1 | grep -c -e '^mt verify: OK'
exit=0
--- stdout
1
--- stderr
### R18
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt decode --offline --transaction - - - < v0.txt 2>&1 | head -1
exit=0
--- stdout
error: unexpected argument 4 (1 character) found
--- stderr
### R19
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt repair --in v0.txt - - < v0.txt 2>&1 | head -1
exit=0
--- stdout
error: unexpected argument 4 (1 character) found
--- stderr
### R20
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; sleep 4 | timeout 2 script -qfec 'mt decode' /dev/null | grep -c 'mt: reading .* from stdin — end with Ctrl-D'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R21
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; sleep 4 | timeout 2 script -qfec 'mt decode -' /dev/null | grep -c -F 'mt: reading the mt1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R22
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; sleep 4 | timeout 2 script -qfec 'mt verify --in -' /dev/null | grep -c -F 'mt: reading the mt1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R23
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; sleep 4 | timeout 2 script -qfec 'mt inspect --offline' /dev/null | grep -c -F 'mt: reading the mt1 strings, one per line, or a transaction from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R24
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; sleep 4 | timeout 2 script -qfec 'mt verify --in v0.txt --transaction -' /dev/null | grep -c -F 'mt: reading the transaction from stdin — end with Ctrl-D. (Or give it with --transaction FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R25
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt decode --offline < v0.txt 2>&1 >/dev/null | grep -c 'from stdin'
exit=1
--- stdout
0
--- stderr
### R26
$ (sleep 1; printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax; sleep 3) | timeout 3 script -qfec 'mt decode' /dev/null 2>/dev/null | grep -c ex9wr2cvky023
exit=0
--- stdout
1
--- stderr
### R27
$ sleep 4 | timeout 2 script -qfec 'mt decode - -' /dev/null | grep -c -e 'both read stdin' -e 'end with Ctrl-D'
exit=1
--- stdout
0
--- stderr
### R28
$ sleep 4 | timeout 2 script -qfec 'mt encode --offline' /dev/null | grep -c -e '^mt encode: reading a transaction from stdin\.' -e 'end with Ctrl-D\. (Or'
exit=0
--- stdout
1
--- stderr

Session terminated, killing shell... ...killed.
### R29
$ sleep 4 | timeout 2 script -qfec 'mt repair' /dev/null | grep -c 'end with Ctrl-D'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R30
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; set -o pipefail; mt encode --offline --in tx.hex --out - | cat; e=$?; test -e ./- && echo 'a file ./- exists'; exit $e
exit=0
--- stdout
a file ./- exists
--- stderr
WARNING: nLockTime 96 is BELOW this build's reference height 963759.

  This transaction is not meaningfully time-locked -- its lock height
  passed before mt was built. Treat it as spendable now.

WARNING: --offline: no node was asked — mt did not check the chain before you cut.

  These are the questions a node would have answered, and mt has NOT:
  
  - are these inputs still unspent, or did something else take them?
  - what fee does this actually pay?
  - how far away is the locktime, in real blocks?
### O30
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; set -o pipefail; mt encode --offline --in tx.hex | cat; e=$?; test -e ./- && echo 'a file ./- exists'; exit $e
exit=0
--- stdout
mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax
mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp
mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5
mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz
mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve
mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf
--- stderr
WARNING: nLockTime 96 is BELOW this build's reference height 963759.

  This transaction is not meaningfully time-locked -- its lock height
  passed before mt was built. Treat it as spendable now.

WARNING: --offline: no node was asked — mt did not check the chain before you cut.

  These are the questions a node would have answered, and mt has NOT:
  
  - are these inputs still unspent, or did something else take them?
  - what fee does this actually pay?
  - how far away is the locktime, in real blocks?
### R31
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; umask 022; mt encode --offline --in tx.hex --out - > f 2>e.txt; e=$?; grep -c 'REFUSED — §8.2h' e.txt; test -e ./- && echo 'a file ./- exists'; exit $e
exit=0
--- stdout
0
a file ./- exists
--- stderr
### R32
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt encode --offline --in tx.hex --out ./- 2>/dev/null; e=$?; test -e ./- && echo 'a file ./- exists'; exit $e
exit=0
--- stdout
a file ./- exists
--- stderr
### R33
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; set -o pipefail; mt repair --out - < v0.txt | cat; e=$?; test -e ./- && echo 'a file ./- exists'; exit $e
exit=0
--- stdout
a file ./- exists
--- stderr
mt repair: no correction applied — 6 chunks, set 0x2dcf2, transaction re-derives its id.

WARNING: the strings went into - — and they are BEARER, exactly like the plate.

  mt created that file mode 0600, so only its owner can read it today
  — that is what --out is for, and a shell redirect cannot do it.
  The mode still becomes dangerous the moment the file is copied,
  moved into a backup, or its parent relaxed. Wherever that is, anyone
  who reads it can broadcast this transaction: it is the engraving, in
  a form that copies itself.
  
  If it landed in a FILE, keep it with the damaged plates: it is the
### O33
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; set -o pipefail; mt repair < v0.txt | cat; e=$?; test -e ./- && echo 'a file ./- exists'; exit $e
exit=0
--- stdout
mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax
mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp
mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5
mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz
mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve
mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf
--- stderr
mt repair: no correction applied — 6 chunks, set 0x2dcf2, transaction re-derives its id.

WARNING: the strings just left this terminal — and they are BEARER, exactly like the plate.

  stdout is not a terminal, so the strings went somewhere that keeps
  them — a file, a pipe, or another program. mt did not choose that
  file's mode; `--out <FILE>` is the channel where it does. Wherever
  that is, anyone who reads it can broadcast this transaction: it is
  the engraving, in a form that copies itself.
  
  If it landed in a FILE, keep it with the damaged plates: it is the
  record of what mt corrected. Destroy it only once the plates are
### R34
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt encode --json --out - < tx.hex; e=$?; test -e ./- && echo 'a file ./- exists'; exit $e
exit=64
--- stdout
--- stderr
mt encode: REFUSED — §10.10, --json has no meaning for `encode`

  `--json` serialises the inspection REPORT, and this verb does not
  print one: `encode`'s stdout is the mt1 strings themselves, and
  `verify` answers with a verdict and a margin report.
  
  mt refuses rather than accepting the flag and ignoring it — a
  caller who asks for machine output and gets prose with exit 0 will
  parse something out of the prose.

  Use `mt inspect --json` or `mt decode --json` for the report.
### R35
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; printf old > f; chmod 644 f; mt encode --offline --in tx.hex --out /dev/stdout > f 2>e.txt; e=$?; grep -c '^mt: replaced' e.txt; stat -c %a f; grep -c '' f; exit $e
exit=0
--- stdout
0
600
6
--- stderr
### R40
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; printf old > r.txt; mt encode --offline --in tx.hex --out r.txt 2>&1 >/dev/null | grep -c '^mt: replaced r.txt$'
exit=1
--- stdout
0
--- stderr
### R41
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; printf old > r.txt; mt encode --offline --in tx.hex --out r.txt 2>&1 >/dev/null | grep -B1 '^WARNING: the strings went into'; grep -c '' r.txt
exit=0
--- stdout

WARNING: the strings went into r.txt — and they are BEARER, exactly like the plate.
6
--- stderr
### R42
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt encode --offline --in tx.hex --out r.txt 2>&1 >/dev/null | grep -c 'replaced'
exit=1
--- stdout
0
--- stderr
### R43
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; printf old > 'a b.txt'; mt encode --offline --in tx.hex --out 'a b.txt' 2>&1 >/dev/null | grep '^mt: replaced' || echo 'no replace line'
exit=0
--- stdout
no replace line
--- stderr
### R44
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; printf old > ./-r.txt; mt encode --offline --in tx.hex --out=-r.txt 2>&1 >/dev/null | grep '^mt: replaced' || echo 'no replace line'
exit=0
--- stdout
no replace line
--- stderr
### R45
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; printf old > "$(printf 'a\tb.txt')"; mt encode --offline --in tx.hex --out "$(printf 'a\tb.txt')" 2>&1 >/dev/null | grep '^mt: replaced' || echo 'no replace line'
exit=0
--- stdout
no replace line
--- stderr
### R46
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; printf old > t.txt; ln -s t.txt l.txt; mt encode --offline --in tx.hex --out l.txt 2>&1 >/dev/null | grep '^mt: replaced'; test -L l.txt && echo 'l.txt is still a link'
exit=0
--- stdout
l.txt is still a link
--- stderr
### R47
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; printf old > qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq; mt encode --offline --in tx.hex --out qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq 2>&1 >/dev/null | grep '^mt: replaced' || echo 'no replace line'
exit=0
--- stdout
no replace line
--- stderr
### R48
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; printf old > r.txt; mt repair --out r.txt < v0.txt 2>&1 >/dev/null | grep -e '^mt: replaced' -e '^WARNING: the strings went into' -e '^note:'
exit=0
--- stdout
WARNING: the strings went into r.txt — and they are BEARER, exactly like the plate.
note: `mt repair` is deprecated and will be removed in a later release; use `mnemonic repair --mt1`, which reads the same input and exits the same way.
--- stderr
### R49
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mkdir d; mt encode --offline --in tx.hex --out d 2>&1 >/dev/null | grep -e 'replaced' -e '^mt: cannot write'
exit=0
--- stdout
mt: cannot write the output: d: Is a directory (os error 21)
--- stderr
### R51
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; f=/dev/shm/mt-stdio-r51-$$; printf old > $f; mt encode --offline --in tx.hex --out $f 2>&1 >/dev/null | grep -c '^mt: replaced /dev/shm/mt-stdio-r51-'; rm -f $f
exit=0
--- stdout
0
--- stderr
### R52
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; cp tx.hex t.hex; mt encode --offline --in t.hex --out t.hex 2>&1 | head -1; grep -c '' t.hex
exit=0
--- stdout
mt encode: REFUSED — §8.2i, --out t.hex is the same file as --in t.hex
1
--- stderr
### R53
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; mt encode --offline --out /dev/stdin < tx.hex 2>&1 | head -1
exit=0
--- stdout
mt encode: REFUSED — §8.2i, --out /dev/stdin is the same file as standard input
--- stderr
### R54
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt decode --offline < v0.txt 2>&1 >> v0.txt | head -1
exit=0
--- stdout
mt decode: REFUSED — §8.2i, standard output is the same file as standard input
--- stderr
### Q55
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; cp tx.hex t.hex; mt encode --offline --in - --out t.hex < t.hex 2>e.txt; e=$?; grep -c '^mt: replaced t.hex$' e.txt; head -c 4 t.hex; echo; exit $e
exit=8
--- stdout
0
0200
--- stderr
### Q56
$ printf '%s\n' 020000000001017c8da925af70e49a12b0cea7b639df5037c87b7fa61f262b86ac32c47aa3ba1a0000000000fdffffff02404b4c0000000000160014c1de0dd435d1d4ad97ed1f51d63f91c800cc4eab3ea1b92901000000160014751097c299d6354fbb2c5a84512dd708f2902f5e0247304402207debc7d89984c7717940b622504318d2c184966a618b32cf8b700d0f125b3ffa02206ef875f9c0b5931e0ea1cf0c109bdb8512835c8e51526f99b3419929a2ea7259012103718f5fd45b926226357e2b0400574b41a32d0bf0ae69a02eebea5fbc542ff52060000000 > tx.hex; chmod 600 tx.hex; cp tx.hex t.hex; mt encode --offline --out t.hex < t.hex 2>e.txt; e=$?; grep -c '^mt: replaced t.hex$' e.txt; head -c 4 t.hex; echo; exit $e
exit=8
--- stdout
0
0200
--- stderr
### Q57
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; cp v0.txt ty.txt; printf '\n' >> ty.txt; cp ty.txt ty.orig; mt repair --out ty.txt < ty.txt 2>e.txt; e=$?; head -1 e.txt; cmp -s ty.txt ty.orig && echo unchanged; exit $e
exit=8
--- stdout
mt repair: REFUSED — §8.2i, --out ty.txt is the same file as standard input
unchanged
--- stderr
### Q58
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; cp v0.txt ty.txt; printf '\n' >> ty.txt; cp ty.txt ty.orig; mt repair - --out ty.txt < ty.txt 2>e.txt; e=$?; head -1 e.txt; cmp -s ty.txt ty.orig && echo unchanged; exit $e
exit=8
--- stdout
mt repair: REFUSED — §8.2i, --out ty.txt is the same file as standard input
unchanged
--- stderr
### Q59
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; cp v0.txt ty.txt; printf '\n' >> ty.txt; cp ty.txt ty.orig; mt repair --in - --out ty.txt < ty.txt 2>e.txt; e=$?; head -1 e.txt; cmp -s ty.txt ty.orig && echo unchanged; exit $e
exit=8
--- stdout
mt repair: REFUSED — §8.2i, --out ty.txt is the same file as standard input
unchanged
--- stderr
### R60
$ mt decode --in /nonexistent 2>&1 | grep -c /nonexistent
exit=0
--- stdout
1
--- stderr
### R61
$ mt decode --in /nonexistent
exit=32
--- stdout
--- stderr
mt decode: REFUSED — §1.1e, cannot read /nonexistent

  The file could not be opened: No such file or directory (os error
  2).
### R62
$ mt encode --in /nonexistent
exit=32
--- stdout
--- stderr
mt encode: REFUSED — §8.2e, cannot read /nonexistent

  The file could not be opened: No such file or directory (os error
  2).
### R63
$ printf '%s\n' mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax mt1p9h8jqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636cls8zxg0najlzunp mt1p9h8jqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qd8pwskxfl7ju5 mt1p9h8jqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsfcglv7zx43yaz mt1p9h8jqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyssuvddxvwqze4ve mt1p9h8jqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq5k5y2ye5nv8yf > v0.txt; mt verify --in v0.txt --transaction /nonexistent
exit=32
--- stdout
--- stderr
mt verify: REFUSED — §1.1, cannot read /nonexistent

  No such file or directory (os error 2)
### R64
$ mt verify --in /nonexistent 2>&1 | head -1; mt inspect --in /nonexistent 2>&1 | head -1; mt repair --in /nonexistent 2>&1 | head -1
exit=0
--- stdout
mt verify: REFUSED — §1.1e, cannot read /nonexistent
mt inspect: REFUSED — §1.1e, cannot read /nonexistent
mt repair: REFUSED — §1.1e, cannot read /nonexistent
--- stderr
### R65
$ mt decode --in qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq 2>e.txt; grep -c 'cannot read the --in file' e.txt; grep -c 'cannot read the --in value' e.txt
exit=0
--- stdout
0
1
--- stderr
### R66
$ mt decode --in ./- 2>&1 | head -1
exit=0
--- stdout
mt decode: REFUSED — §1.1e, cannot read ./-
--- stderr
