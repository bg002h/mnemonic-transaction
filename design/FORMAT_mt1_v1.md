# The mt1 format, version 1

This page is complete: with it, and with the public description of a Bitcoin
transaction (BIP-144 and what came before it), every mt1 plate can be read
without any program of this project. Where another text of this repository
says something else, this page is right. The numbers in the block below are read out
of this page and run on the published vectors by `crates/mt-codec/tests/format_page.rs`.

```
prefix       = mt
alphabet     = qpzry9x8gf2tvdw0s3jn54khce6mua7l
header bits  = 5 20 15 15
bytes a string = 40
start        = 0x23181b3
generator    = 0x19dc500ce73fde210 0x1bfae00def77fe529 0x1fbd920fffe7bee52 0x1739640bdeee3fdad 0x07729a039cfc75f5a
end          = 0x1a2fc877f9528d7c1
```

## 1. What the strings hold

One final Bitcoin transaction in its network form, with the witness if it has one:
the hex that `sendrawtransaction` takes, as bytes. Nothing is added to it.

## 2. How it is cut

`L` bytes make `n = ceil(L / 40)` strings, at most 32,768 (1,310,720 bytes). Each holds
`ceil(L / n)` bytes in order, the last one the rest. No other division is an mt1 plate.

## 3. One string

`mt1`, then 26 to 88 characters. Each character is a number from 0 to 31, its place in the
alphabet above (`q` = 0, `l` = 31). Case says nothing; write one case, read both.

1. **11 characters of header**, 55 bits, highest bit first:
   version (5 bits, the first character: 1, `p`), set number (20), number of strings
   less one (15), number of this string counted from 0 (15). The set number is the first five hex digits
   of the transaction id as it is displayed. The first 8 characters are the same on all strings of a set.
2. **The bytes of this string**, 8 bits to 5 bits, highest bit first, the last character filled up
   with zero bits.
3. **13 characters of checksum.**

The transaction id does not cover the witness. Two signings of one transaction have the same
set number, and their strings can be told apart only by comparing them. A plate may say which signing it is:
the line `SIGNED COPY` with the first 8 characters of the wtxid (BIP-141), which covers the whole transaction.
Without a witness these are the first 8 of the transaction id. A set that gives another number holds a wrong
string, or strings of two signings. The line is not part of a string.

## 4. The checksum

It is the 13 character code of BIP-93 with another prefix and another end value. `generator` is five
numbers `g0` to `g4`. For a list of numbers below 32:

    r = start
    for each v:  b = r >> 60
                 r = ((r & 0x0fffffffffffffff) << 5) ^ v
                 for i = 0 to 4: if bit i of b is set, r = r ^ g[i]

The list begins with the five numbers `3 3 0 13 20` (the letters `m` and `t`: high bits, a zero, low bits). BIP-93
does not show such a step for its own prefix, because its start value already contains it; mt1 uses the
same start value and feeds its own prefix after it.

- To read: feed `3 3 0 13 20`, then all characters after `mt1`. The string is whole when `r = end`.
- To write: feed `3 3 0 13 20`, the header and the bytes, then thirteen zeros. The checksum is `r ^ end`,
  65 bits, highest bits first, 5 bits a character.

`end` is the first 65 bits of the SHA-256 of `shibbolethnumstransaction`.

Up to 4 wrong characters in a string can be put right. Missing or doubled characters cannot. With 5 or more
wrong characters the correction can end at another string that is whole too: about 1 in 7,500 for five characters at
random places, about 1 in 80 when all five places lie in steps of three.

## 5. What a reader refuses

- a string whose checksum does not hold and cannot be put right with 4 characters;
- **a version other than 1. This comes first, before any other field**, and one such string refuses
  the whole input;
- a number of the string that is not below the number of strings;
- strings of two set numbers or two counts, a missing string, two different strings for one number (the same
  string twice is one);
- a division other than that of section 2, and a whole character that holds no part of a byte;
- bytes that are not exactly one transaction, or a transaction whose id does not begin with the set number.

Fill bits that are not zero are read by `mt verify` and `mt decode`; no writer makes them, and `mt repair` refuses them.

## 6. The short form

After a first string in full, the other strings of the set may stand without their first 11 characters (`mt1`
and the 8 that are the same). Put them back before reading.

## 7. Example

`mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax` is string 1 of 6 of the
vector `even` (`crates/mt-codec/src/test_vectors/mt1_v1.json`). `p` is version 1; `9h8j` is 0x2dcf2, and the transaction id begins
with `2dcf2`; `qq9` is 5, so there are 6 strings; `qqq` is 0, the first one. The next 60 characters are 37 bytes and four fill
bits, and begin `02000000 0001`. The last 13 characters are the checksum.
