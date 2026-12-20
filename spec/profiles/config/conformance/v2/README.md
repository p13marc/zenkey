# `config.v2`'s fixtures

The fixtures of [`../../v2.md`](../../v2.md). Each file states its format
in its `description`. Every value in them was computed by an independent
reading of the text, in Python with the standard library, and checked,
never blessed. A second reader, written apart, read every record and
request back.

**But for two sequences.** `lifecycle.json`'s last two cases, text 0.9's
(#1277), were computed by zk2py's owner (`Core` in
[`impl/python/zk2py/config_v2.py`](../../../../../impl/python/zk2py/config_v2.py)),
and read back by the reference unchanged. Their check, §2.5's row 15,
was written in zk2py and in the reference in the same change, by one
author. The two readers agree on those cases, but are not independent
there.

| File | Rules | What it pins |
|---|---|---|
| [`derive.json`](derive.json) | §2.2, §3 | `config.groups` read: the declared groups, the derived types with their tags, or the reasons in order; and the contract's lint, its findings in order |
| [`records.json`](records.json) | §2.3, §3 | An owner's state written as a record, its bytes, its put and its reply; records read back, or refused; two revisions read by each other |
| [`validation.json`](validation.json) | §2.5, §2.10, §2.13, §2.18 | A request against a state: accepted, or the refusal and its error form; desired documents refused whole |
| [`window.json`](window.json) | §2.8 | The window, the deadline and `apply_at`, rounded up to whole seconds, and their codes |
| [`lifecycle.json`](lifecycle.json) | §2.3, §2.5 to §2.14, §2.17 | One owner's puts, replies and events, step by step: the put before the reply, the as-of mark, tokens, runs and replayed first answers |
| [`redaction.json`](redaction.json) | §2.15 | What carries a sensitive value: nothing on the wire, a redacted edit, no device words |

**The test contract** is [`../contracts/rfcfg.v1.toml`](../contracts/rfcfg.v1.toml),
with its packed file [`../contracts/rfcfg.json`](../contracts/rfcfg.json)
and the standard schema [`../../config.v2.json`](../../config.v2.json). Its
six groups are the scenarios' owner's ([`../../scenarios-v2.md`](../../scenarios-v2.md)).
The packed file holds the six group types, then the eight derived types.
Every file here but `derive.json`'s own cases and the `kinds` and `text`
sections reads that contract.

**The `kinds` sections** are text 0.7's. `records.json`,
`validation.json` and `lifecycle.json` each hold one. They read another
declaration, `derive.json`'s case of the four kinds:
- `tx`, a hot group of a fixed-point, an enum, an int and a bool
  parameter;
- `band`, a reach group of a fixed-point one.

Each section states it under `groups`. What they pin (§2.2, §2.18):
- a value's spelling;
- the codes a parameter leaves unused;
- what a desired document's value is read as;
- converging by codes.

`lifecycle.json`'s section adds a `desire` step. It gives the owner a
desired document. The sections were computed as the rest was. No
implementation's answer was read.

**The `text` sections** are text 0.8's. `records.json`,
`validation.json`, `lifecycle.json` and `redaction.json` each hold one.
They read a third declaration, `derive.json`'s last case:
- `station`, a hot group of a text of at most 8 bytes, a sensitive text
  of at most 12, and a bool;
- `bearer`, a reach group of a text of at most 20 bytes.

Each section states it under `groups`. What they pin (§2.2, §2.5, §2.15,
§2.18):
- a text at its bound in multi-byte characters, and one a byte over;
- the empty text, U+0000, and a character of four bytes;
- each unused code of a text, and `length` before `code`;
- a text never shortened, in a request and in a desired document;
- a sensitive text: no bit of the record, and requests of one length.

`redaction.json`'s section names its group under `group`. Its `expect`
holds that group's part of the record under the group's name, where the
file's own cases say `sim`. The sections were computed as the rest was.
No implementation's answer was read. One expectation was first stated
wrongly: `length`, for a record cut after a text whose length is above
its bound. Core §7.6 reads the fields in order, so that text is refused
first, `code`. The text settled it, and two cases now show both orders.

**`config.v1`'s fixtures** ([`../`](../)) still hold the rules this text
keeps by reference. These hold what it adds or changes.
