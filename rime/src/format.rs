//! Numbers and bytes as text, the way the components show them. Plain
//! functions, not widgets: a host uses them in its own sentences too, so a
//! size reads the same in a caption, a status bar and a [`hex_view`].
//!
//! [`hex_view`]: crate::widgets::hex_view

/// `1234567` as `1,234,567`.
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Bytes shown on each line of a [`hex_dump`].
pub const HEX_LINE: usize = 8;

/// `bytes` as a hex dump: [`HEX_LINE`] bytes a line, the offset first and the
/// printable ASCII after (anything else as `.`). At most `max` bytes are
/// shown, rounded down to whole lines; a last line says how many were left
/// out. Safe to draw whatever the bytes are: nothing but hex digits, ASCII
/// graphics and spaces gets through.
pub fn hex_dump(bytes: &[u8], max: usize) -> String {
    let shown = max - max % HEX_LINE;
    let mut lines: Vec<String> = bytes
        .chunks(HEX_LINE)
        .take(shown / HEX_LINE)
        .enumerate()
        .map(|(i, chunk)| {
            let hex: Vec<String> = chunk.iter().map(|b| format!("{b:02x}")).collect();
            let ascii: String = chunk
                .iter()
                .map(|&b| {
                    if b.is_ascii_graphic() || b == b' ' {
                        b as char
                    } else {
                        '.'
                    }
                })
                .collect();
            format!(
                "{:04x}  {:<width$}  {ascii}",
                i * HEX_LINE,
                hex.join(" "),
                width = HEX_LINE * 3 - 1
            )
        })
        .collect();
    if bytes.len() > shown {
        lines.push(format!(
            "… {} more bytes",
            grouped((bytes.len() - shown) as u64)
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
#[path = "format_tests.rs"]
mod tests;
