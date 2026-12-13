/// GameServer text files are GBK. ASCII passes through unchanged.
pub fn decode_gbk(bytes: &[u8]) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gbk_chinese_round_trip() {
        let (bytes, _, _) = encoding_rs::GBK.encode("两湖区");
        assert_eq!(decode_gbk(bytes.as_ref()), "两湖区");
    }
}
