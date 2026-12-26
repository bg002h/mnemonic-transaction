#!/usr/bin/env python3
"""Make bare_multisig_signed_v1.json: which raw transactions are fully signed,
as a throwaway regtest node (Bitcoin Core) judges them, and compare `mt encode`
with it.

Keys are hardened children of BIP-32 test vector 1's master key (published).
Every coin is an output of a hand-built funding transaction. Bitcoin Core
signs the bare multisig, P2PK and P2PKH spends (signrawtransactionwithkey, with
a part of the keys for a part of the signatures). Core's signer does not know
the hand-written scripts (OP_NOT OP_VERIFY, OP_IF branches), so this script signs
those and Core only judges them. Each row records `testmempoolaccept` and whether
a block holding the transaction is valid (`generateblock`). "Core takes it" means
the block is valid.

`script_sig_alone` is what the transaction says without the script it spends:
`signed`, `not_signed`, or `cannot_tell` (an empty item and then signatures only:
finished where the script needs that many, half-signed where it needs more).

The fixed rows are all written. Of the random bare k-of-n rows (n up to 3, a
random part of the signatures) every Nth is written; all of them are compared
with `mt encode --qr --offline`, and the counts are printed. Nothing is written
if Core's verdict on a row is not what the row was built to be.

Usage: scripts/gen-bare-multisig-signed.py <new-empty-datadir> <mt-binary> <out.json>
"""

import hashlib
import hmac
import json
import random
import subprocess
import sys

XPRV = (
    "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi"
)
ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
RPCPORT = 18943
RANDOM_ROWS = 600
RANDOM_SEED = 20261225
KEPT_EVERY = 5
SHAPES = [(1, 1), (1, 2), (2, 2), (1, 3), (2, 3), (3, 3)]
COIN = 100_000
PAID = 90_000

P = 2**256 - 2**32 - 977
N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
G = (
    0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
    0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8,
)


def sha(b):
    return hashlib.sha256(b).digest()


def dsha(b):
    return sha(sha(b))


def h160(b):
    return hashlib.new("ripemd160", sha(b)).digest()


def add(a, b):
    if a is None:
        return b
    if b is None:
        return a
    if a[0] == b[0]:
        if (a[1] + b[1]) % P == 0:
            return None
        lam = 3 * a[0] * a[0] * pow(2 * a[1], -1, P) % P
    else:
        lam = (b[1] - a[1]) * pow(b[0] - a[0], -1, P) % P
    x = (lam * lam - a[0] - b[0]) % P
    return (x, (lam * (a[0] - x) - a[1]) % P)


def mul(k, point=G):
    r = None
    while k:
        if k & 1:
            r = add(r, point)
        point = add(point, point)
        k >>= 1
    return r


def b58check_decode(s):
    n = 0
    for ch in s:
        n = n * 58 + ALPHABET.index(ch)
    raw = n.to_bytes(82, "big")
    body, check = raw[:-4], raw[-4:]
    assert dsha(body)[:4] == check
    return body


def b58check_encode(body):
    raw = body + dsha(body)[:4]
    n = int.from_bytes(raw, "big")
    out = ""
    while n:
        n, r = divmod(n, 58)
        out = ALPHABET[r] + out
    return "1" * (len(raw) - len(raw.lstrip(b"\x00"))) + out


class Key:
    def __init__(self, index):
        body = b58check_decode(XPRV)
        chain, parent = body[13:45], int.from_bytes(body[46:78], "big")
        data = b"\x00" + parent.to_bytes(32, "big") + (0x80000000 + index).to_bytes(4, "big")
        left = hmac.new(chain, data, hashlib.sha512).digest()[:32]
        self.d = (int.from_bytes(left, "big") + parent) % N
        x, y = mul(self.d)
        self.pub = bytes([2 + (y & 1)]) + x.to_bytes(32, "big")
        self.wif = b58check_encode(b"\xef" + self.d.to_bytes(32, "big") + b"\x01")

    def sign(self, digest):
        """A low-S DER signature with the SIGHASH_ALL byte."""
        z = int.from_bytes(digest, "big")
        k = int.from_bytes(sha(self.d.to_bytes(32, "big") + digest), "big") % N
        r = mul(k)[0] % N
        s = pow(k, -1, N) * (z + r * self.d) % N
        s = min(s, N - s)

        def der_int(v):
            b = v.to_bytes(33, "big").lstrip(b"\x00")
            if b[0] & 0x80:
                b = b"\x00" + b
            return b"\x02" + bytes([len(b)]) + b

        body = der_int(r) + der_int(s)
        return b"\x30" + bytes([len(body)]) + body + b"\x01"


def varint(n):
    if n < 0xFD:
        return bytes([n])
    if n < 0x10000:
        return b"\xfd" + n.to_bytes(2, "little")
    return b"\xfe" + n.to_bytes(4, "little")


def push(data):
    if not data:
        return b"\x00"
    if len(data) < 0x4C:
        return bytes([len(data)]) + data
    if len(data) < 0x100:
        return b"\x4c" + bytes([len(data)]) + data
    return b"\x4d" + len(data).to_bytes(2, "little") + data


def op_n(n):
    return bytes([0x50 + n])


def multisig(k, keys):
    return op_n(k) + b"".join(push(key.pub) for key in keys) + op_n(len(keys)) + b"\xae"


def p2pk(key):
    return push(key.pub) + b"\xac"


def p2pkh(key):
    return b"\x76\xa9" + push(h160(key.pub)) + b"\x88\xac"


def p2wpkh(key):
    return b"\x00" + push(h160(key.pub))


def p2sh(script):
    return b"\xa9" + push(h160(script)) + b"\x87"


def p2wsh(script):
    return b"\x00" + push(sha(script))


class Spend:
    """A version 2 transaction: inputs [(txid_hex, vout)], outputs [(sat, spk)]."""

    def __init__(self, inputs, outputs):
        self.inputs = inputs
        self.outputs = outputs
        self.script_sigs = [b""] * len(inputs)
        self.witnesses = [[] for _ in inputs]

    def _outpoint(self, i):
        txid, vout = self.inputs[i]
        return bytes.fromhex(txid)[::-1] + vout.to_bytes(4, "little")

    def _outputs(self):
        out = varint(len(self.outputs))
        for sat, spk in self.outputs:
            out += sat.to_bytes(8, "little") + varint(len(spk)) + spk
        return out

    def hex(self):
        segwit = any(self.witnesses)
        b = (2).to_bytes(4, "little") + (b"\x00\x01" if segwit else b"")
        b += varint(len(self.inputs))
        for i, script_sig in enumerate(self.script_sigs):
            b += self._outpoint(i) + varint(len(script_sig)) + script_sig + b"\xfd\xff\xff\xff"
        b += self._outputs()
        if segwit:
            for items in self.witnesses:
                b += varint(len(items))
                for item in items:
                    b += varint(len(item)) + item
        return (b + bytes(4)).hex()

    def legacy_digest(self, i, script_code):
        b = (2).to_bytes(4, "little") + varint(len(self.inputs))
        for j in range(len(self.inputs)):
            code = script_code if i == j else b""
            b += self._outpoint(j) + varint(len(code)) + code + b"\xfd\xff\xff\xff"
        return dsha(b + self._outputs() + bytes(4) + (1).to_bytes(4, "little"))

    def v0_digest(self, i, script_code, amount):
        prevouts = b"".join(self._outpoint(j) for j in range(len(self.inputs)))
        sequences = b"\xfd\xff\xff\xff" * len(self.inputs)
        outputs = self._outputs()[len(varint(len(self.outputs))) :]
        b = (2).to_bytes(4, "little") + dsha(prevouts) + dsha(sequences) + self._outpoint(i)
        b += varint(len(script_code)) + script_code + amount.to_bytes(8, "little")
        b += b"\xfd\xff\xff\xff" + dsha(outputs) + bytes(4) + (1).to_bytes(4, "little")
        return dsha(b)


def pushes(script):
    """The pushed items of a push-only scriptSig."""
    items, pos = [], 0
    while pos < len(script):
        op = script[pos]
        pos += 1
        if op == 0x4C:
            op, pos = script[pos], pos + 1
        elif op == 0x4D:
            op, pos = int.from_bytes(script[pos : pos + 2], "little"), pos + 2
        assert op <= 0xFFFF
        items.append(script[pos : pos + op])
        pos += op
    return items


def first_script_sig(hex_tx):
    d = bytes.fromhex(hex_tx)
    assert d[4] == 1, "one input"
    pos = 5 + 36
    length, pos = d[pos], pos + 1
    if length == 0xFD:
        length, pos = int.from_bytes(d[pos : pos + 2], "little"), pos + 2
    return d[pos : pos + length]


def is_der(item):
    return 9 <= len(item) <= 73 and item[0] == 0x30 and item[1] == len(item) - 3


def script_sig_alone(script_sig, has_witness):
    """What a reader that does not know the spent script can say of an input."""
    items = [] if has_witness else pushes(script_sig)
    if has_witness:
        return "signed"  # every witness row here is a finished one
    if not any(is_der(i) for i in items):
        return "not_signed"
    if items[0] or not all(is_der(i) or not i for i in items):
        return "signed"
    return "cannot_tell" if all(items[1:]) else "not_signed"


def main(datadir, mt, out):
    base = ["-regtest", f"-datadir={datadir}", f"-rpcport={RPCPORT}"]

    def cli(*args):
        cmd = ["bitcoin-cli", *base, "-rpcwait", "-stdin", str(args[0])]
        given = "".join(f"{a}\n" for a in args[1:])
        r = subprocess.run(cmd, input=given, capture_output=True, text=True)
        if r.returncode:
            raise RuntimeError(f"{args[0]}: {r.stderr.strip()}")
        text = r.stdout.strip()
        try:
            return json.loads(text)
        except json.JSONDecodeError:
            return text

    rng = random.Random(RANDOM_SEED)
    pool = [Key(i) for i in range(12)]
    miner = Key(100)
    pay = p2wpkh(Key(101))
    a, b, c = pool[0], pool[1], pool[2]

    # A spend the row was built from: (name, scriptPubKey, maker, taken by Core).
    rows = []

    def signed_by_core(spk, signers):
        def make(spend):
            prev = [{"txid": spend.inputs[0][0], "vout": spend.inputs[0][1], "scriptPubKey": spk.hex()}]
            r = cli(
                "signrawtransactionwithkey",
                spend.hex(),
                json.dumps([k.wif for k in signers]),
                json.dumps(prev),
            )
            return r["hex"]

        return make

    def multi_row(name, k, keys, signers):
        rows.append((name, multisig(k, keys), signed_by_core(multisig(k, keys), signers), len(signers) == k))

    # Finished bare multisig.
    multi_row("bare_1_of_1", 1, [a], [a])
    multi_row("bare_1_of_2", 1, [a, b], [b])
    multi_row("bare_2_of_2", 2, [a, b], [a, b])
    multi_row("bare_1_of_3", 1, [a, b, c], [c])
    multi_row("bare_2_of_3", 2, [a, b, c], [a, c])
    multi_row("bare_3_of_3", 3, [a, b, c], [a, b, c])
    # Bare multisig with a part of its signatures, and with none.
    multi_row("bare_2_of_2_first_signature_only", 2, [a, b], [a])
    multi_row("bare_2_of_2_second_signature_only", 2, [a, b], [b])
    multi_row("bare_2_of_3_one_signature", 2, [a, b, c], [b])
    multi_row("bare_3_of_3_one_signature", 3, [a, b, c], [c])
    multi_row("bare_3_of_3_two_signatures", 3, [a, b, c], [a, c])
    multi_row("bare_1_of_2_no_signature", 1, [a, b], [])
    multi_row("bare_2_of_3_no_signature", 2, [a, b, c], [])
    # Other bare outputs.
    rows.append(("p2pk", p2pk(a), signed_by_core(p2pk(a), [a]), True))
    rows.append(("p2pkh", p2pkh(a), signed_by_core(p2pkh(a), [a]), True))

    def signed_here(script_code, items_of):
        def make(spend):
            sign = lambda key: key.sign(spend.legacy_digest(0, script_code))
            spend.script_sigs[0] = b"".join(push(i) for i in items_of(sign))
            return spend.hex()

        return make

    # `<signature> OP_0`, no dummy in front: OP_NOT turns the 0 into 1.
    op_not = b"\x91\x69" + p2pk(a)
    rows.append(("bare_op_not_op_verify_signature_op_0", op_not, signed_here(op_not, lambda s: [s(a), b""]), True))

    # An empty item that chooses a branch, behind a redeem script.
    either = b"\x63" + push(a.pub) + b"\x67" + push(b.pub) + b"\x68\xac"
    branch = b"\x63" + p2pk(a) + b"\x67" + multisig(1, [b, c]) + b"\x68"
    rows.append(
        ("p2sh_if_signature_op_0", p2sh(either), signed_here(either, lambda s: [s(b), b"", either]), True)
    )
    rows.append(
        (
            "p2sh_if_multisig_dummy_signature_op_0",
            p2sh(branch),
            signed_here(branch, lambda s: [b"", s(b), b"", branch]),
            True,
        )
    )

    def witness_row(name, nested):
        redeem = p2wsh(branch)
        spk = p2sh(redeem) if nested else redeem

        def make(spend):
            sig = b.sign(spend.v0_digest(0, branch, COIN))
            spend.witnesses[0] = [b"", sig, b"", branch]
            if nested:
                spend.script_sigs[0] = push(redeem)
            return spend.hex()

        rows.append((name, spk, make, True))

    witness_row("p2wsh_if_multisig_dummy_signature_empty", False)
    witness_row("p2sh_p2wsh_if_multisig_dummy_signature_empty", True)
    fixed = len(rows)

    for i in range(RANDOM_ROWS):
        k, n = rng.choice(SHAPES)
        keys = rng.sample(pool, n)
        count = k if rng.random() < 0.5 else rng.randrange(k)
        signers = rng.sample(keys, count)
        multi_row(f"random_{i:03}_{k}_of_{n}_signatures_{count}", k, keys, signers)

    # Rows with a coin list of their own, after the random ones and out of a second
    # funding transaction, so that the rows above keep their bytes:
    # (name, scriptPubKeys, scriptSig items of each input, taken by Core, the input
    # the row is about).
    def spent_with(*items_of):
        def make(spend, spks):
            for i, items in enumerate(items_of):
                sign = lambda key, i=i: key.sign(spend.legacy_digest(i, spks[i]))
                spend.script_sigs[i] = b"".join(push(item) for item in items(sign))
            return spend.hex()

        return make

    def uncompressed(key):
        x, y = mul(key.d)
        return b"\x04" + x.to_bytes(32, "big") + y.to_bytes(32, "big")

    two, three = multisig(2, [a, b]), multisig(3, [a, b, c])
    two_uncompressed = op_n(2) + push(uncompressed(a)) + push(uncompressed(b)) + op_n(2) + b"\xae"
    half_two = lambda s: [b"", s(a), b""]
    extra = [
        ("bare_2_of_2_one_signature_no_padding", [two], spent_with(lambda s: [b"", s(a)]), False, 0),
        ("bare_3_of_3_one_signature_no_padding", [three], spent_with(lambda s: [b"", s(a)]), False, 0),
        ("bare_3_of_3_two_signatures_no_padding", [three], spent_with(lambda s: [b"", s(a), s(b)]), False, 0),
        ("bare_2_of_2_uncompressed_keys", [two_uncompressed], spent_with(lambda s: [b"", s(a), s(b)]), True, 0),
        ("bare_2_of_2_uncompressed_keys_first_signature_only", [two_uncompressed], spent_with(half_two), False, 0),
        # Enough signatures, and an empty item among the two the script reads.
        (
            "bare_2_of_3_two_signatures_and_an_empty_place",
            [multisig(2, [a, b, c])],
            spent_with(lambda s: [b"", s(a), b"", s(c)]),
            False,
            0,
        ),
        # Finished, and the scriptSig alone reads as half-signed: the last empty
        # item takes the OP_ELSE branch of a bare script no wallet makes.
        ("bare_if_multisig_dummy_signature_op_0", [branch], spent_with(lambda s: [b"", s(b), b""]), True, 0),
        (
            "two_inputs_p2pkh_and_bare_2_of_2_first_signature_only",
            [p2pkh(c), two],
            spent_with(lambda s: [s(c), c.pub], half_two),
            False,
            1,
        ),
        (
            "two_inputs_p2pkh_and_bare_2_of_2",
            [p2pkh(c), two],
            spent_with(lambda s: [s(c), c.pub], lambda s: [b"", s(a), s(b)]),
            True,
            1,
        ),
    ]

    subprocess.run(["bitcoind", *base, "-daemonwait", "-listen=0", "-connect=0"], check=True)
    try:
        mine_to = cli("getdescriptorinfo", f"wpkh({miner.pub.hex()})")["descriptor"]
        mined = cli("generatetodescriptor", 101, mine_to)

        def fund(block, spks):
            """Pays COIN to each script out of the coinbase of `block`."""
            coinbase = cli("getblock", block)["tx"][0]
            value = 50 * 100_000_000
            funding = Spend(
                [(coinbase, 0)],
                [(COIN, spk) for spk in spks] + [(value - COIN * len(spks) - 100_000, pay)],
            )
            sig = miner.sign(funding.v0_digest(0, p2pkh(miner), value))
            funding.witnesses[0] = [sig, miner.pub]
            cli("generateblock", mine_to, json.dumps([funding.hex()]))
            return cli("decoderawtransaction", funding.hex())["txid"]

        def judge(name, hex_tx, built_signed):
            verdict = cli("testmempoolaccept", json.dumps([hex_tx]))[0]
            try:
                cli("generateblock", mine_to, json.dumps([hex_tx]), "false")
                consensus = True
            except RuntimeError:
                consensus = False
            assert consensus == built_signed, (name, verdict, consensus)
            return verdict, consensus

        fund_txid = fund(mined[0], [row[1] for row in rows])

        judged, differ, kept = [], [], []
        for index, (name, _, make, built_signed) in enumerate(rows):
            hex_tx = make(Spend([(fund_txid, index)], [(PAID, pay)]))
            verdict, consensus = judge(name, hex_tx, built_signed)
            run = subprocess.run(
                [mt, "encode", "--qr", "--offline"], input=hex_tx, capture_output=True, text=True
            )
            mt_signed = run.returncode == 0
            if not mt_signed:
                assert run.returncode == 2, (name, run.returncode, run.stderr)
            if mt_signed != consensus:
                differ.append(name)
            entry = {
                "name": name,
                "signed": consensus,
                "script_pubkey": rows[index][1].hex(),
                "testmempoolaccept": verdict["allowed"],
                "hex": hex_tx,
            }
            segwit = bytes.fromhex(hex_tx)[4] == 0
            entry["script_sig_alone"] = script_sig_alone(b"" if segwit else first_script_sig(hex_tx), segwit)
            if not verdict["allowed"]:
                entry["reject_reason"] = verdict["reject-reason"]
            if index < fixed and name.startswith("bare_") and "op_not" not in name:
                entry["script_sig_items"] = len(pushes(first_script_sig(hex_tx)))
            judged.append(entry)
            if index < fixed or (index - fixed) % KEPT_EVERY == 0:
                kept.append(entry)

        extra_txid = fund(mined[1], [spk for row in extra for spk in row[1]])
        vout = 0
        for name, spks, make, built_signed, about in extra:
            coins = [(extra_txid, vout + i) for i in range(len(spks))]
            vout += len(spks)
            spend = Spend(coins, [(PAID, pay)])
            hex_tx = make(spend, spks)
            verdict, consensus = judge(name, hex_tx, built_signed)
            entry = {
                "name": name,
                "signed": consensus,
                "script_pubkey": spks[about].hex(),
                "testmempoolaccept": verdict["allowed"],
                "hex": hex_tx,
                "script_sig_alone": script_sig_alone(spend.script_sigs[about], False),
            }
            if about:
                entry["input"] = about
            if not verdict["allowed"]:
                entry["reject_reason"] = verdict["reject-reason"]
            kept.append(entry)

        doc = {
            "source": "mnemonic-transaction scripts/gen-bare-multisig-signed.py",
            "node": cli("getnetworkinfo")["subversion"],
            "keys": "hardened children of the BIP-32 test vector 1 master key, regtest",
            "rule": "crates/mt-cli/src/validate.rs, bare_script_sig_not_fully_signed",
            "signed": "a block holding the transaction is valid to the node",
            "script_sig_alone": "what the input says without the script it spends: signed, not_signed, or cannot_tell",
            "input": "the input the row and its script_pubkey are about, 0 where absent",
            "random": {
                "seed": RANDOM_SEED,
                "compared": RANDOM_ROWS,
                "kept": f"every {KEPT_EVERY}th",
            },
            "vectors": kept,
        }
        with open(out, "w", encoding="utf-8") as f:
            json.dump(doc, f, indent=1)
            f.write("\n")

        for e in judged[:fixed]:
            print(
                e["name"],
                "signed" if e["signed"] else "unsigned",
                "testmempoolaccept" if e["testmempoolaccept"] else e["reject_reason"],
            )
        random_rows = judged[fixed:]
        signed = sum(e["signed"] for e in random_rows)
        accepted = sum(e["testmempoolaccept"] for e in random_rows)
        random_differ = [n for n in differ if n.startswith("random_")]
        print(
            f"random: {len(random_rows)} compared, {signed} signed, {len(random_rows) - signed} not, "
            f"testmempoolaccept took {accepted}, mt differs on {len(random_differ)}"
        )
        print(f"fixed: {fixed} rows, mt differs on: {[n for n in differ if n not in random_differ]}")
        print(f"written: {len(kept)} rows")
    finally:
        subprocess.run(["bitcoin-cli", *base, "stop"], check=False)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2], sys.argv[3])
