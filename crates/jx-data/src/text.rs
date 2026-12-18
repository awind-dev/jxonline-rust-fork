/// GameServer text files are UTF-8 (optional BOM) or GBK. ASCII passes through unchanged.
pub fn decode_gbk(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        if let Ok(utf8) = std::str::from_utf8(rest) {
            return utf8.to_string();
        }
    }
    let (text, _, _) = encoding_rs::GBK.decode(bytes);
    let mut text = text.into_owned();
    if text.starts_with('\u{feff}') {
        text.remove(0);
    }
    text
}

pub fn encode_gbk(text: &str) -> Vec<u8> {
    encoding_rs::GBK.encode(text).0.into_owned()
}

/// Decode text preferring UTF-8 (stripping an optional UTF-8 BOM), falling back to GBK.
pub fn decode_text_utf8_first(bytes: &[u8]) -> String {
    let body = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    if let Ok(text) = std::str::from_utf8(body) {
        return text.to_owned();
    }
    decode_gbk(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gbk_chinese_round_trip() {
        let (bytes, _, _) = encoding_rs::GBK.encode("两湖区");
        assert_eq!(decode_gbk(bytes.as_ref()), "两湖区");
    }

    #[test]
    fn utf8_bom_decodes_vietnamese() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice("Võ Sư: Chúc mừng ngươi đã học thành Khinh Công!".as_bytes());
        assert_eq!(
            decode_gbk(&bytes),
            "Võ Sư: Chúc mừng ngươi đã học thành Khinh Công!"
        );
    }

    #[test]
    fn utf8_first_prefers_utf8_bom_then_gbk() {
        let mut utf8_bom = vec![0xEF, 0xBB, 0xBF];
        utf8_bom.extend_from_slice("Thiên Hoàng Long Khí".as_bytes());
        assert_eq!(
            decode_text_utf8_first(&utf8_bom),
            "Thiên Hoàng Long Khí"
        );
        assert_eq!(decode_text_utf8_first("巴陵县".as_bytes()), "巴陵县");
        let (gbk, _, _) = encoding_rs::GBK.encode("两湖区");
        assert_eq!(decode_text_utf8_first(gbk.as_ref()), "两湖区");
    }
}
