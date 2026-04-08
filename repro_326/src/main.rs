use derivre::{JsonQuoteOptions, RegexAst, RegexBuilder};

fn main() {
    println!("=== derivre json_quote ByteConcat tail-drop bug (issue #326) ===\n");

    let options = JsonQuoteOptions::regular();

    // Long string (78 bytes) — exceeds MAX_BYTE_CONCAT (31), so mk_literal
    // splits it into 3 chained ByteConcat nodes. The \n at byte offset 43
    // lands in the middle chunk, triggering the bug.
    let long = "Welcome, dear Rosencrantz and Guildenstern!\nMoreover that we much did long to ";
    println!("Long string ({} bytes, triggers ByteConcat chunking):", long.len());
    let mut b1 = RegexBuilder::new();
    let lit1 = b1.mk(&RegexAst::Literal(long.to_string())).unwrap();
    let q1 = b1.json_quote(lit1, &options).unwrap();
    let mut rx1 = b1.to_regex(q1);
    let expected_long =
        "\"Welcome, dear Rosencrantz and Guildenstern!\\nMoreover that we much did long to \"";
    println!("  Expected matches: {}  <-- should be true\n", rx1.is_match(expected_long));

    // Short string (11 bytes) — fits in a single ByteConcat, no chunking needed.
    let short = "hello\nworld";
    println!("Short string ({} bytes, single ByteConcat, no chunking):", short.len());
    let mut b2 = RegexBuilder::new();
    let lit2 = b2.mk(&RegexAst::Literal(short.to_string())).unwrap();
    let q2 = b2.json_quote(lit2, &options).unwrap();
    let mut rx2 = b2.to_regex(q2);
    let expected_short = "\"hello\\nworld\"";
    println!("  Expected matches: {}  <-- should be true", rx2.is_match(expected_short));
}
