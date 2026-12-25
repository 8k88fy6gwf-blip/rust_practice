//! Project 0.17: Append-Only Key-Value Log File — Reference Solution.

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

pub struct KvLog {
    path: PathBuf,
    map: HashMap<String, String>,
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

impl KvLog {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(&path)?;
        let mut map = HashMap::new();

        for line in BufReader::new(file).lines() {
            let line = line?;
            if let Some(rest) = line.strip_prefix("SET\t") {
                if let Some((k, v)) = rest.split_once('\t') {
                    map.insert(unescape(k), unescape(v));
                }
            } else if let Some(k) = line.strip_prefix("DEL\t") {
                map.remove(&unescape(k));
            }
        }

        Ok(Self { path, map })
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    fn append_line(&self, line: &str) -> io::Result<()> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        let mut writer = BufWriter::new(file);
        writeln!(writer, "{line}")?;
        writer.flush()
    }

    pub fn set(&mut self, key: &str, value: &str) -> io::Result<()> {
        self.append_line(&format!("SET\t{}\t{}", escape(key), escape(value)))?;
        self.map.insert(key.to_string(), value.to_string());
        Ok(())
    }

    pub fn remove(&mut self, key: &str) -> io::Result<Option<String>> {
        self.append_line(&format!("DEL\t{}", escape(key)))?;
        Ok(self.map.remove(key))
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn compact(&mut self) -> io::Result<()> {
        let tmp = self.path.with_extension("log.tmp");
        {
            let file = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&tmp)?;
            let mut writer = BufWriter::new(file);
            for (k, v) in &self.map {
                writeln!(writer, "SET\t{}\t{}", escape(k), escape(v))?;
            }
            writer.flush()?;
        }
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}
