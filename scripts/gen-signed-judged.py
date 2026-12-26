#!/usr/bin/env python3
"""Make signed_judged_v1.json: random transactions of every kind of input a wallet
makes and some that none does, unsigned, half signed, finished, or signed with
another hash type, each judged by a throwaway regtest node (Bitcoin Core).

One to four inputs: bare, P2SH, P2WSH and P2SH-P2WSH multisig; P2PK, P2PKH, P2WPKH
and P2SH-P2WPKH; an `and` of two keys; branches and a threshold by hand; taproot by
key and by script (`pk`, `and`, `multi_a`); pay-to-anchor. Each output script stands
in `spent`. `valid` is whether a block holding the transaction is valid
(`generateblock`), and `good` whether this input was built to be. A transaction is
valid exactly when each input is good: the script stops at a row where Core says
otherwise, so each form is judged by the rows where it is the only fault.

The keys are those of gen-bare-multisig-signed.py (published). The comparison with
`mt` is crates/mt-cli/tests/signed_judged.rs, which reads another file of rows from
MT_JUDGED_ROWS and asks the node that MT_JUDGED_CLI names.

With --limits it makes script_limits_v1.json instead: for each limit of Bitcoin Core's
script interpreter a spend one below it, one at it and one above it, and spends of a
tapscript, which has fewer limits. With --heavy one more, valid and long, which is
past the work `mt` does for one transaction (800 kB, so it is not in the repository).

Usage: scripts/gen-signed-judged.py <new-empty-datadir> <out.json> [count] [seed]
       [--limits] [--heavy] [--keep]
`bitcoind` and `bitcoin-cli` come from PATH. With --keep the node goes on running.
"""

import importlib.util
import json
import pathlib
import random
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True  # no scripts/__pycache__ in the repository
spec = importlib.util.spec_from_file_location("bare", HERE / "gen-bare-multisig-signed.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)

RPCPORT = 18944
COUNT = 500
SEED = 20261225
COIN = 100_000
PAID = 20_000
CHECKSIG, CHECKSIGVERIFY, CHECKSIGADD = b"\xac", b"\xad", b"\xba"
ANCHOR = bytes.fromhex("51024e73")
OTHER_TYPES = [0x02, 0x03, 0x81, 0x82, 0x83]
push, op_n, varint = g.push, g.op_n, g.varint


def tagged(tag, data):
    t = g.sha(tag.encode())
    return g.sha(t + t + data)


def even(d):
    """The key whose point has an even y (BIP-340), and its x."""
    x, y = g.mul(d)
    return (d if y % 2 == 0 else g.N - d), x.to_bytes(32, "big")


def schnorr(d, digest):
    d, x = even(d)
    k = int.from_bytes(tagged("BIP0340/nonce", d.to_bytes(32, "big") + digest), "big") % g.N
    k, r = even(k)
    e = int.from_bytes(tagged("BIP0340/challenge", r + x + digest), "big") % g.N
    return r + ((k + e * d) % g.N).to_bytes(32, "big")


def leaf_hash(script):
    return tagged("TapLeaf", b"\xc0" + varint(len(script)) + script)


def tweaked(key, root):
    """The private key of the output, its x, and the parity of its y."""
    d, x = even(key.d)
    t = int.from_bytes(tagged("TapTweak", x + root), "big")
    out = (d + t) % g.N
    point = g.mul(out)
    return out, point[0].to_bytes(32, "big"), point[1] & 1


class Tx(g.Spend):
    """The other hash types, and taproot."""

    spent = ()

    def _one_output(self, i):
        sat, spk = self.outputs[i]
        return sat.to_bytes(8, "little") + varint(len(spk)) + spk

    def legacy(self, i, code, kind):
        base, alone = kind & 0x1F, kind & 0x80
        which = [i] if alone else range(len(self.inputs))
        b = (2).to_bytes(4, "little") + varint(len(which))
        for j in which:
            c = code if j == i else b""
            seq = bytes(4) if j != i and base in (2, 3) else b"\xfd\xff\xff\xff"
            b += self._outpoint(j) + varint(len(c)) + c + seq
        if base == 2:
            b += b"\x00"
        elif base == 3:
            b += varint(i + 1) + (b"\xff" * 8 + b"\x00") * i + self._one_output(i)
        else:
            b += self._outputs()
        return g.dsha(b + bytes(4) + kind.to_bytes(4, "little"))

    def v0(self, i, code, kind):
        base, alone, none = kind & 0x1F, kind & 0x80, bytes(32)
        points = b"".join(self._outpoint(j) for j in range(len(self.inputs)))
        outputs = b"".join(self._one_output(j) for j in range(len(self.outputs)))
        b = (2).to_bytes(4, "little") + (none if alone else g.dsha(points))
        b += none if alone or base in (2, 3) else g.dsha(b"\xfd\xff\xff\xff" * len(self.inputs))
        b += self._outpoint(i) + varint(len(code)) + code + COIN.to_bytes(8, "little")
        b += b"\xfd\xff\xff\xff"
        b += none if base == 2 else g.dsha(self._one_output(i) if base == 3 else outputs)
        return g.dsha(b + bytes(4) + kind.to_bytes(4, "little"))

    def v1(self, i, leaf, kind):
        """BIP-341; `leaf` is the hash of the leaf for a script path."""
        base, alone = kind & 3, kind & 0x80
        n = range(len(self.inputs))
        b = b"\x00" + bytes([kind]) + (2).to_bytes(4, "little") + bytes(4)
        if not alone:
            b += g.sha(b"".join(self._outpoint(j) for j in n))
            b += g.sha(COIN.to_bytes(8, "little") * len(self.inputs))
            b += g.sha(b"".join(varint(len(s)) + s for s in self.spent))
            b += g.sha(b"\xfd\xff\xff\xff" * len(self.inputs))
        if base not in (2, 3):
            b += g.sha(b"".join(self._one_output(j) for j in range(len(self.outputs))))
        b += b"\x02" if leaf else b"\x00"
        if alone:
            b += self._outpoint(i) + COIN.to_bytes(8, "little")
            b += varint(len(self.spent[i])) + self.spent[i] + b"\xfd\xff\xff\xff"
        else:
            b += i.to_bytes(4, "little")
        if base == 3:
            b += g.sha(self._one_output(i))
        if leaf:
            b += leaf + b"\x00" + b"\xff" * 4
        return tagged("TapSighash", b)


class Build:
    def __init__(self, rng):
        self.rng = rng
        self.pool = [g.Key(i) for i in range(12)]

    def row(self, kind, where, script, items, state, **more):
        return dict(kind=kind, where=where, script=script, items=items, state=state, **more)

    def multisig(self, state):
        """`state`: finished, unsigned, half or broken."""
        rng = self.rng
        where = rng.choice(["bare", "bare", "p2sh", "p2wsh", "nested"])
        n = rng.randrange(4, 7) if rng.random() < 0.12 else rng.randrange(1, 4)
        k = rng.randrange(1, n + 1)
        if state == "half" and k == 1:
            n = max(n, 2)
            k = rng.randrange(2, n + 1)
        keys = rng.sample(self.pool, n)
        chosen = sorted(rng.sample(range(n), k))
        part = chosen[: rng.randrange(1, k)] if state == "half" else chosen
        form = rng.choice(["unpadded", "padded", "slots", "front"]) if state == "half" else state

        def items(sign):
            sigs = [sign(keys[i]) for i in part]
            return {
                "finished": [b"", *sigs],
                "broken": sigs,
                "unsigned": [b""] * (k + 1),
                "unpadded": [b"", *sigs],
                "padded": [b"", *sigs] + [b""] * (k - len(sigs)),
                "front": [b""] * (k + 1 - len(sigs)) + sigs,
                "slots": [b""] + [sign(keys[i]) if i in part else b"" for i in range(n)],
            }[form]

        return self.row("multisig", where, g.multisig(k, keys), items, state, form=form)

    def one_key(self, state):
        a = self.rng.choice(self.pool)
        kind = self.rng.choice(["p2pk", "p2pkh", "p2wpkh", "nested_wpkh"])
        if state == "half" and kind == "p2pk":
            kind = "p2wpkh"

        def items(sign):
            sig = [b""] if state == "unsigned" else [sign(a)]
            return sig if kind == "p2pk" or state == "half" else [*sig, a.pub]

        if kind == "p2pk":
            return self.row(kind, "bare", g.p2pk(a), items, state)
        where = {"p2pkh": "bare", "p2wpkh": "wpkh", "nested_wpkh": "nested_wpkh"}[kind]
        # Half: the signature stands there without its public key.
        return self.row(kind, where, g.p2pkh(a), items, state, key=a)

    def two_keys(self, state):
        a, b = self.rng.sample(self.pool, 2)
        where = self.rng.choice(["bare", "p2sh", "p2wsh", "nested"])
        first = self.rng.random() < 0.5
        script = push(a.pub) + CHECKSIGVERIFY + push(b.pub) + CHECKSIG

        def items(sign):
            sb = sign(b) if state == "finished" or state == "half" and not first else b""
            sa = sign(a) if state == "finished" or state == "half" and first else b""
            return [sb, sa]

        return self.row("and", where, script, items, state)

    def by_hand(self, state):
        a, b, c = self.rng.sample(self.pool, 3)
        kind = self.rng.choice(["if_sig", "if_multisig", "thresh"])
        where = self.rng.choice(["p2sh", "p2wsh", "nested"])
        done = state == "finished"
        if kind == "if_sig":
            script = b"\x63" + push(a.pub) + b"\x67" + push(b.pub) + b"\x68" + CHECKSIG
            items = lambda s: [s(b) if done else b"", b""]
        elif kind == "if_multisig":
            script = b"\x63" + g.p2pk(a) + b"\x67" + g.multisig(1, [b, c]) + b"\x68"
            items = lambda s: [b"", s(c) if done else b"", b""]
        else:
            # thresh(1,pk(a),s:pk(b),s:pk(c)): an empty item for each key not used.
            script = push(a.pub) + b"\xac\x7c" + push(b.pub) + b"\xac\x93\x7c"
            script += push(c.pub) + b"\xac\x93\x51\x87"
            items = lambda s: [b"", s(b) if done else b"", b""]
        return self.row(kind, where, script, items, state)

    def key_path(self, state):
        a = self.rng.choice(self.pool)
        out, x, _ = tweaked(a, b"")
        items = lambda sign: [] if state == "unsigned" else [sign(out)]
        return self.row("tr_key", "tr_key", b"", items, state, spk=b"\x51" + push(x))

    def script_path(self, state):
        rng = self.rng
        n = rng.randrange(2, 5)
        keys = rng.sample(self.pool, n)
        xs = [even(k.d)[1] for k in keys]
        kind = rng.choice(["tr_pk", "tr_and", "tr_multi_a", "tr_multi_a"])
        if state == "half" and kind == "tr_pk":
            kind = "tr_and"
        if kind == "tr_pk":
            script, needed, n = push(xs[0]) + CHECKSIG, 1, 1
        elif kind == "tr_and":
            script, needed, n = push(xs[0]) + CHECKSIGVERIFY + push(xs[1]) + CHECKSIG, 2, 2
        else:
            needed = rng.randrange(2 if state == "half" else 1, n + 1)
            script = push(xs[0]) + CHECKSIG
            script += b"".join(push(x) + CHECKSIGADD for x in xs[1:]) + op_n(needed) + b"\x9c"
        held = {"unsigned": 0, "finished": needed}.get(state) if state != "half" else None
        held = rng.randrange(1, needed) if held is None else held
        who = set(rng.sample(range(n), held))
        inner = rng.choice(self.pool)
        root = leaf_hash(script)
        branch = b""
        if rng.random() < 0.5:
            branch = g.sha(b"another leaf")
            root = tagged("TapBranch", b"".join(sorted([root, branch])))
        _, x, parity = tweaked(inner, root)
        control = bytes([0xC0 + parity]) + even(inner.d)[1] + branch
        # The last key's item lies lowest.
        items = lambda sign: [sign(keys[i].d) if i in who else b"" for i in reversed(range(n))]
        return self.row(kind, "tr_script", script, items, state, spk=b"\x51" + push(x), control=control)

    def anchor(self):
        return self.row("anchor", "anchor", b"", lambda sign: [], "finished", spk=ANCHOR)

    def input(self, state):
        kinds = [self.multisig, self.multisig, self.one_key, self.two_keys, self.key_path,
                 self.script_path, self.script_path]
        if state == "broken":
            return self.multisig(state)
        if state == "half":
            return self.rng.choice([self.multisig, self.one_key, self.two_keys, self.script_path])(state)
        if state == "finished" and self.rng.random() < 0.06:
            return self.anchor()
        return self.rng.choice([*kinds, self.by_hand])(state)

    def transaction(self):
        rng = self.rng
        m = rng.choice([1, 1, 2, 2, 3, 4])
        states = ["finished"] * m
        if rng.random() < 0.55:
            wrong = {rng.randrange(m)} | {j for j in range(m) if rng.random() < 0.15}
            for j in wrong:
                states[j] = rng.choice(["unsigned", "half", "half", "broken"])
        rows = [self.input(s) for s in states]
        for r in rows:
            other = r["state"] == "finished" and r["kind"] != "anchor" and rng.random() < 0.08
            r["type"] = rng.choice(OTHER_TYPES) if other else 0x01
            # Taproot leaves SIGHASH_DEFAULT out of the signature.
            if r["where"].startswith("tr") and not other and rng.random() < 0.8:
                r["type"] = 0x00
        return rows


NOP, DROP, DUP, ONE = b"\x61", b"\x75", b"\x76", b"\x51"


def limits(build, heavy):
    """One input for each transaction, and one signature in each."""
    a = build.pool[0]
    x = even(a.d)[1]
    check, tap_check = g.p2pk(a), push(x) + CHECKSIG
    rows = []

    def add(name, over, where, script, items):
        rows.append(build.row(name, where, script, items, "broken" if over else "finished"))

    def tap(name, over, script, items, nodes=0):
        root, path = leaf_hash(script), b""
        for n in range(nodes):
            node = g.sha(bytes([n]))
            root, path = tagged("TapBranch", b"".join(sorted([root, node]))), path + node
        _, out, parity = tweaked(a, root)
        control = bytes([0xC0 + parity]) + x + path
        rows.append(build.row(name, "tr_script", script, lambda sign: items(sign(a.d)),
                              "broken" if over else "finished", spk=b"\x51" + push(out), control=control))

    def unread(n):
        """A branch that does not run, of `n` bytes that are pushes."""
        return b"\x00\x63" + b"\x00" * n + b"\x68"

    for by in (-1, 0, 1):
        over = by > 0
        one = lambda sign: [sign(a)]
        for where in ("bare", "p2sh", "p2wsh"):
            add("operations", over, where, NOP * (200 + by) + check, one)
            branch = b"\x00\x63" + NOP * (198 + by) + b"\x68"
            add("operations_not_run", over, where, branch + check, one)
            keys = NOP * (197 + by) + g.multisig(1, build.pool[:3])
            add("operations_of_keys", over, where, keys, lambda sign: [b"", sign(a)])
        for where in ("bare", "p2wsh"):
            # A node keeps no coin of a bare script above the limit (`IsUnspendable`).
            if where == "p2wsh" or not over:
                add("script_size", over, where, unread(9_997 - len(check) + by) + check, one)
            large = b"\x07" * (520 + by)
            add("item_pushed", over, where, push(large) + DROP + check, one)
            not_run = b"\x00\x63" + push(large) + b"\x68"
            add("item_not_run", over, where, not_run + check, one)
            add("item_given", over, where, DROP + check, lambda sign, e=large: [sign(a), e])

        def script_sig(sign, size=10_000 + by):
            sig = sign(a)
            left = size - len(push(sig))
            return [b"\x07" * 520] * (left // 523) + [b""] * (left % 523) + [sig]

        add("script_sig_size", over, "bare", check, script_sig)
        add("stack", over, "bare", check + ONE * (999 + by), one)
        given = [b"\x01"] * (998 + by)
        add("items_given", over, "bare", check, lambda sign, e=given: [*e, sign(a)])
        first = [b"\x01"] * (998 + by)
        add("items_given_and_dropped", over, "bare", DROP + check,
            lambda sign, e=first: [*e, sign(a), b"\x01"])
        tap("items_given", over, DROP * (999 + by) + tap_check,
            lambda sig, n=999 + by: [sig] + [b"\x01"] * n)
        n = 998 + by
        both = b"\x6b" * 500 + ONE + DROP * (n - 499) + tap_check
        tap("alt_stack", over, both, lambda sig, n=n: [sig] + [b"\x01"] * n)
        tap("item_given", over, DROP + tap_check, lambda sig, e=large: [sig, e])
        tap("item_pushed", over, push(large) + DROP + tap_check, lambda sig: [sig])
        tap("depth", over, tap_check, lambda sig: [sig], 128 + by)
        # Eleven checks of one signature, for a witness of 500 bytes.
        checks = (DUP + push(x) + CHECKSIGVERIFY) * 10
        fill = 500 - (1 + 65 + 3 + len(checks + tap_check) + 34) - by
        tap("signature_weight", over, NOP * fill + checks + tap_check, lambda sig: [sig])

    # A version 0 script cannot take off so many: it must end with one item.
    add("items_given", True, "p2wsh", DROP * 200 + check, lambda sign: [b"\x01"] * 1000 + [sign(a)])
    # What a tapscript may.
    tap("tapscript_size_and_operations", False, NOP * 10_001 + tap_check, lambda sig: [sig])
    # OP_SUCCESS80 goes before every limit (BIP-342).
    tap("success_over_limits", False, b"\x50" + push(b"\x07" * 521) + tap_check,
        lambda sig: [sig] + [b""] * 1000 + [b"\x07" * 521])
    if heavy:
        hashes = DUP + b"\xa8" + DROP
        tap("heavy", False, hashes * 130_000 + DROP + tap_check, lambda sig: [sig, b"\x07" * 520])
    for r in rows:
        r["type"] = 0x00 if r["where"] == "tr_script" else 0x01
    return [[r] for r in rows]


def spk(r):
    where, script = r["where"], r["script"]
    if where == "bare":
        return script
    if where == "p2sh":
        return g.p2sh(script)
    if where == "p2wsh":
        return g.p2wsh(script)
    if where == "nested":
        return g.p2sh(g.p2wsh(script))
    if where == "wpkh":
        return g.p2wpkh(r["key"])
    if where == "nested_wpkh":
        return g.p2sh(g.p2wpkh(r["key"]))
    return r["spk"]


def signed(rows, payee):
    tx = Tx([r["coin"] for r in rows], [(PAID, g.p2wpkh(payee))] * len(rows))
    tx.spent = [spk(r) for r in rows]
    for j, r in enumerate(rows):
        where, script, kind = r["where"], r["script"], r["type"]
        if where in ("tr_key", "tr_script"):
            leaf = leaf_hash(script) if where == "tr_script" else None
            tail = bytes([kind]) if kind else b""
            sign = lambda d: schnorr(d, tx.v1(j, leaf, kind)) + tail
        elif where in ("p2wsh", "nested", "wpkh", "nested_wpkh"):
            sign = lambda key: key.sign(tx.v0(j, script, kind))[:-1] + bytes([kind])
        else:
            sign = lambda key: key.sign(tx.legacy(j, script, kind))[:-1] + bytes([kind])
        items = r["items"](sign)
        if where == "bare":
            tx.script_sigs[j] = b"".join(push(x) for x in items)
        elif where == "p2sh":
            tx.script_sigs[j] = b"".join(push(x) for x in [*items, script])
        elif where in ("p2wsh", "nested"):
            tx.witnesses[j] = [*items, script]
        elif where == "tr_script":
            tx.witnesses[j] = [*items, script, r["control"]]
        else:
            tx.witnesses[j] = items
        if where == "nested":
            tx.script_sigs[j] = push(g.p2wsh(script))
        if where == "nested_wpkh":
            tx.script_sigs[j] = push(g.p2wpkh(r["key"]))
        r["signatures"] = sum(1 for x in items if len(x) in (64, 65) or x[:1] == b"\x30")
    return tx


def main(datadir, out, count, seed, keep, limit_rows, heavy):
    base = ["-regtest", f"-datadir={datadir}", f"-rpcport={RPCPORT}"]

    def cli(*args):
        cmd = ["bitcoin-cli", *base, "-rpcwait", "-stdin", str(args[0])]
        given = "".join(f"{a}\n" for a in args[1:])
        r = subprocess.run(cmd, input=given, capture_output=True, text=True)
        if r.returncode:
            raise RuntimeError(f"{args[0]}: {r.stderr.strip()}")
        try:
            return json.loads(r.stdout)
        except json.JSONDecodeError:
            return r.stdout.strip()

    build = Build(random.Random(seed))
    miner, payee = g.Key(100), g.Key(101)
    if limit_rows:
        transactions = limits(build, heavy)
    else:
        transactions = [build.transaction() for _ in range(count)]
    flat = [r for rows in transactions for r in rows]
    node = ["bitcoind", *base, "-daemon", "-listen=0", "-connect=0", "-txindex=1"]
    subprocess.run(node, check=True, stdout=subprocess.DEVNULL)
    try:
        version = cli("getnetworkinfo")["subversion"]
        mine_to = cli("getdescriptorinfo", f"wpkh({miner.pub.hex()})")["descriptor"]
        size = 60 if limit_rows else 200  # a block holds the large scripts of 60 rows
        groups = [flat[x : x + size] for x in range(0, len(flat), size)]
        blocks = cli("generatetodescriptor", 101 + len(groups), mine_to)
        value = 50 * 100_000_000
        for block, group in zip(blocks, groups):
            coinbase = cli("getblock", block)["tx"][0]
            rest = value - COIN * len(group) - 1_000_000
            coins = [(COIN, spk(r)) for r in group] + [(rest, g.p2wpkh(payee))]
            fund = g.Spend([(coinbase, 0)], coins)
            digest = fund.v0_digest(0, g.p2pkh(miner), value)
            fund.witnesses[0] = [miner.sign(digest), miner.pub]
            cli("generateblock", mine_to, json.dumps([fund.hex()]))
            txid = cli("decoderawtransaction", fund.hex())["txid"]
            for vout, r in enumerate(group):
                r["coin"] = (txid, vout)
        made = []
        for rows in transactions:
            tx = signed(rows, payee)
            why = ""
            try:
                cli("generateblock", mine_to, json.dumps([tx.hex()]), "false")
            except RuntimeError as e:
                why = str(e).splitlines()[-1]
            shown = [(r["kind"], r["where"], r["state"], r.get("form"), r["type"]) for r in rows]
            good = all(r["state"] == "finished" for r in rows)
            if good != (not why):
                sys.exit(f"built {good}, Core says {why or 'valid'}: {shown}")
            made.append({
                "hex": tx.hex(),
                "spent": [s.hex() for s in tx.spent],
                "valid": not why,
                "inputs": [
                    {"kind": r["kind"], "where": r["where"], "state": r["state"], "type": r["type"],
                     "signatures": r["signatures"]}
                    for r in rows
                ],
            })
    finally:
        if not keep:
            cli("stop")
    head = {
        "comment": "Made by scripts/gen-signed-judged.py. Regtest, published keys. "
        "valid: Bitcoin Core takes a block that holds the transaction.",
        "judge": version,
        "seed": seed,
    }
    lines = [json.dumps(m, separators=(",", ":")) for m in made]
    text = json.dumps(head)[:-1] + ', "transactions": [\n' + ",\n".join(lines) + "\n]}\n"
    pathlib.Path(out).write_text(text)
    valid = sum(m["valid"] for m in made)
    print(f"{len(made)} transactions, {len(flat)} inputs, {valid} valid, judged by {version}")


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not 2 <= len(args) <= 4:
        sys.exit(__doc__)
    main(args[0], args[1], int(args[2]) if len(args) > 2 else COUNT,
         int(args[3]) if len(args) > 3 else SEED, "--keep" in sys.argv,
         "--limits" in sys.argv, "--heavy" in sys.argv)
