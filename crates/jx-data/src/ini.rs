use std::collections::HashMap;

/// `KIniFile`: sections and keys, ASCII case folded, `;` comments.
#[derive(Debug, Clone, Default)]
pub struct IniFile {
    sections: HashMap<String, HashMap<String, String>>,
}

impl IniFile {
    pub fn parse(text: &str) -> Self {
        let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
        let mut current = String::new();

        for raw in text.split('\n') {
            let line = raw.trim().trim_end_matches('\r').trim_start_matches('\u{feff}');
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                current = fold(name.trim());
                sections.entry(current.clone()).or_default();
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            sections
                .entry(current.clone())
                .or_default()
                .insert(fold(key.trim()), value.trim().to_string());
        }

        Self { sections }
    }

    pub fn section_count(&self) -> usize {
        self.sections.len()
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections
            .get(&fold(section))
            .and_then(|map| map.get(&fold(key)))
            .map(String::as_str)
    }

    pub fn get_int(&self, section: &str, key: &str, default: i32) -> i32 {
        self.get(section, key)
            .and_then(parse_leading_int)
            .unwrap_or(default)
    }

    /// `left,top,right,bottom`, the same order as `KIniFile::GetRect`.
    pub fn get_rect(&self, section: &str, key: &str) -> Option<(i32, i32, i32, i32)> {
        let text = self.get(section, key)?;
        let mut parts = text.split(',');
        let left = parse_leading_int(parts.next()?.trim())?;
        let top = parse_leading_int(parts.next()?.trim())?;
        let right = parse_leading_int(parts.next()?.trim())?;
        let bottom = parse_leading_int(parts.next()?.trim())?;
        Some((left, top, right, bottom))
    }
}

fn fold(text: &str) -> String {
    text.to_ascii_lowercase()
}

fn parse_leading_int(text: &str) -> Option<i32> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let end = text
        .char_indices()
        .skip_while(|(i, c)| (*i == 0 && (*c == '-' || *c == '+')) || c.is_ascii_digit())
        .map(|(i, _)| i)
        .next()
        .unwrap_or(text.len());
    text[..end].parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_and_comments() {
        let ini = IniFile::parse(
            "[MAIN]\r\n; comment\r\nrect=89,90,110,107\r\nIsInDoor=0\r\n[Weather]\r\nWeatherNum=4\r\n",
        );
        assert_eq!(ini.get_rect("main", "Rect"), Some((89, 90, 110, 107)));
        assert_eq!(ini.get_int("MAIN", "IsInDoor", 1), 0);
        assert_eq!(ini.get_int("Weather", "WeatherNum", 0), 4);
        assert_eq!(ini.section_count(), 2);
    }
}
