# Repro for [Issue #326](https://github.com/guidance-ai/llguidance/issues/326)

## Bug

`json_quote` in `derivre` v0.3.8 silently drops the **tail** of a `ByteConcat`
node when the current chunk contains a byte that needs quoting (e.g. `\n`).

Long string literals (>31 bytes) are internally split into chained `ByteConcat`
nodes of ≤31 bytes each. When `json_quote` encounters a chunk whose bytes
include a control character, it splits and re-encodes those bytes but forgets to
append the already-mapped tail expression. Everything after the affected chunk
is silently discarded.

## How to run

```bash
cargo run -p derivre-repro-326
```

Expected output (demonstrating the bug):

```
=== derivre json_quote ByteConcat tail-drop bug (issue #326) ===

Long string (78 bytes, triggers ByteConcat chunking):
  Expected matches: false  <-- BUG: should be true

Short string (11 bytes, single ByteConcat, no chunking):
  Expected matches: true   <-- OK
```

## Root cause

File: `derivre-0.3.8/src/regexbuilder.rs`, line 536

```rust
Expr::ByteConcat(_, bytes, args0) => {
    if bytes.iter().any(|b| byte_needs_quote(*b)) {
        // ... splits bytes, quotes special chars ...
        exprset._mk_concat_vec(acc)   // <-- tail (args[0]) is dropped!
    } else if args[0] == args0 {
        e
    } else {
        let copy = bytes.to_vec();
        exprset.mk_byte_concat(&copy, args[0])  // <-- tail preserved here
    }
}
```

The fix is to append `args[0]` (the mapped tail) to `acc` before calling
`_mk_concat_vec`.
