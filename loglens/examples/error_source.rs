use std::{error::Error, fmt::Display};

#[derive(Debug)]
struct SaveError {
    source: std::io::Error,
}

impl Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "save failed: {}", self.source)
    }
}

impl Error for SaveError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

fn main() {
    let error = SaveError {
        source: std::io::Error::other("disk unavailable"),
    };
    let cause = error.source().expect("source should exist");
    assert_eq!(error.to_string(), "save failed: disk unavailable");
    assert_eq!(cause.to_string(), "disk unavailable");
}
