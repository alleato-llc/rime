use super::*;

#[test]
fn numbers_are_grouped_in_threes() {
    for (n, s) in [
        (0, "0"),
        (999, "999"),
        (1_000, "1,000"),
        (84_336, "84,336"),
        (1_234_567, "1,234,567"),
        (u64::MAX, "18,446,744,073,709,551,615"),
    ] {
        assert_eq!(grouped(n), s);
    }
}

#[test]
fn a_hex_dump_shows_offsets_bytes_and_ascii() {
    assert_eq!(hex_dump(&[], 64), "");
    assert_eq!(
        hex_dump(b"Exif\0\0MM\0*\x1b", 64),
        "0000  45 78 69 66 00 00 4d 4d  Exif..MM\n0008  00 2a 1b                 .*."
    );
}

#[test]
fn a_hex_dump_stops_at_max_and_says_how_much_is_left() {
    let bytes = vec![b'a'; 20];
    let dump = hex_dump(&bytes, 12);
    let lines: Vec<&str> = dump.lines().collect();
    // 12 rounds down to one whole line of eight.
    assert_eq!(lines.len(), 2, "{dump}");
    assert_eq!(lines[1], "… 12 more bytes");
}
