/// `KTabFile`. Row 1 is the header, the same numbering the C++ getters use.
#[derive(Debug, Clone, Default)]
pub struct TabFile {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl TabFile {
    pub fn parse(text: &str) -> Self {
        let mut lines = text.split('\n').map(|line| line.trim_end_matches('\r'));
        let Some(header) = lines.next() else {
            return Self::default();
        };
        if header.is_empty() {
            return Self::default();
        }
        let columns: Vec<String> = header.split('\t').map(|cell| cell.trim().to_string()).collect();
        let rows = lines
            .filter(|line| !line.is_empty())
            .map(|line| line.split('\t').map(|cell| cell.to_string()).collect())
            .collect();
        Self { columns, rows }
    }

    /// Header plus data rows, matching `KTabFile::GetHeight`.
    pub fn height(&self) -> usize {
        if self.columns.is_empty() {
            0
        } else {
            self.rows.len() + 1
        }
    }

    pub fn data_rows(&self) -> usize {
        self.rows.len()
    }

    pub fn column(&self, name: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|column| column.eq_ignore_ascii_case(name))
    }

    /// 1-based row. Row 1 is the header and is not a data row.
    pub fn get(&self, row: usize, column: &str) -> Option<&str> {
        if row < 2 {
            return None;
        }
        let col = self.column(column)?;
        self.rows.get(row - 2)?.get(col).map(String::as_str)
    }

    pub fn get_int(&self, row: usize, column: &str, default: i32) -> i32 {
        self.get(row, column)
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_is_row_one() {
        let tab = TabFile::parse("SkillId\tSkillName\r\n252\t佛法无边\r\n253\t驭毒蚀骨\r\n");
        assert_eq!(tab.height(), 3);
        assert_eq!(tab.data_rows(), 2);
        assert_eq!(tab.get_int(2, "skillid", -1), 252);
        assert_eq!(tab.get(3, "SkillName"), Some("驭毒蚀骨"));
        assert_eq!(tab.get_int(9, "SkillId", -1), -1);
    }
}
