//! Text files with a byte order mark (`UnicodeReader` and `UnicodeWriter`).

use std::io;

use encoding_rs::{EncoderResult, Encoding, UTF_8};

fn unsupported(encoding: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("unsupported encoding '{encoding}'"))
}

/// Whether [`decode`] and [`encode`] know an encoding.
pub fn is_supported(encoding: &str) -> bool {
    encoding.to_ascii_uppercase().starts_with("UTF-32") || Encoding::for_label(encoding.as_bytes()).is_some()
}

/// Decodes a text and returns it with the name of its encoding.
/// The encoding is known if there is a byte order mark. Otherwise, the given one is used; UTF-8 if it is `None`.
pub fn decode(bytes: &[u8], default_encoding: Option<&str>) -> io::Result<(String, String)> {
    const MARKS: [(&[u8], &str); 5] = [
        (&[0, 0, 0xfe, 0xff], "UTF-32BE"),
        (&[0xff, 0xfe, 0, 0], "UTF-32LE"),
        (&[0xef, 0xbb, 0xbf], "UTF-8"),
        (&[0xfe, 0xff], "UTF-16BE"),
        (&[0xff, 0xfe], "UTF-16LE"),
    ];
    let mark = MARKS.iter().find(|m| bytes.starts_with(m.0));
    let (bytes, name) = mark.map_or((bytes, default_encoding.unwrap_or("UTF-8")), |m| (&bytes[m.0.len()..], m.1));
    let upper = name.to_ascii_uppercase();
    let text = if upper.starts_with("UTF-32") {
        let unit = if upper == "UTF-32LE" { u32::from_le_bytes } else { u32::from_be_bytes };
        bytes.chunks(4).map(|b| b.try_into().ok().and_then(|b| char::from_u32(unit(b))).unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
    } else {
        let label = if upper == "UTF-16" { "UTF-16BE" } else { name };
        let encoding = Encoding::for_label(label.as_bytes()).ok_or_else(|| unsupported(name))?;
        encoding.decode_without_bom_handling(bytes).0.into_owned()
    };
    Ok((text, name.into()))
}

/// Encodes a text. UTF-16 and UTF-32 texts get a byte order mark; UTF-8 texts only if `utf8_mark` is set.
/// Chars that the encoding does not have are replaced by question marks.
pub fn encode(text: &str, encoding: &str, utf8_mark: bool) -> io::Result<Vec<u8>> {
    let with_mark = || std::iter::once('\u{feff}').chain(text.chars());
    let units = || with_mark().flat_map(|c| c.encode_utf16(&mut [0; 2]).to_vec());
    Ok(match encoding.to_ascii_uppercase().as_str() {
        "UTF-16LE" => units().flat_map(u16::to_le_bytes).collect(),
        "UTF-16BE" | "UTF-16" => units().flat_map(u16::to_be_bytes).collect(),
        "UTF-32LE" => with_mark().flat_map(|c| (c as u32).to_le_bytes()).collect(),
        "UTF-32BE" | "UTF-32" => with_mark().flat_map(|c| (c as u32).to_be_bytes()).collect(),
        _ => {
            let e = Encoding::for_label(encoding.as_bytes()).ok_or_else(|| unsupported(encoding))?;
            if e == UTF_8 {
                return Ok(if utf8_mark { with_mark().collect::<String>().into_bytes() } else { text.into() });
            }
            let mut encoder = e.new_encoder();
            let (mut out, mut rest) = (Vec::with_capacity(text.len() + 16), text);
            loop {
                let (result, read) = encoder.encode_from_utf8_to_vec_without_replacement(rest, &mut out, true);
                rest = &rest[read..];
                match result {
                    EncoderResult::InputEmpty => break out,
                    EncoderResult::OutputFull => out.reserve(rest.len() * 2 + 16),
                    EncoderResult::Unmappable(_) => out.push(b'?'),
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodings() {
        let text = "Größe € 𝄞\n";
        for e in ["UTF-8", "UTF-16LE", "UTF-16BE", "UTF-32LE", "UTF-32BE"] {
            let bytes = encode(text, e, true).unwrap();
            assert_eq!(decode(&bytes, Some("ISO-8859-1")).unwrap(), (text.into(), e.into()));
        }
        assert_eq!(encode("Größe €𝄞", "ISO-8859-1", false).unwrap(), b"Gr\xf6\xdfe \x80?");
        assert_eq!(decode(b"Gr\xf6\xdfe", Some("windows-1252")).unwrap().0, "Größe");
        assert_eq!(decode(b"a", None).unwrap(), ("a".into(), "UTF-8".into()));
        assert_eq!(decode(b"", None).unwrap().0, "");
        assert!(decode(b"a", Some("foo")).is_err());
        assert!(is_supported("utf-32") && is_supported("ISO-8859-2") && !is_supported("foo"));
    }
}
