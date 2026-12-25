use std::{fmt, path::PathBuf};

/// The file, method and route of one operation.
#[derive(Clone, Debug)]
pub struct Place {
    pub file: PathBuf,
    pub method: String,
    pub route: String,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {} {}", self.file.display(), self.method, self.route)
    }
}
