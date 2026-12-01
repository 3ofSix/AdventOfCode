use std::fs;
use std::io;
use std::path::PathBuf;

/// Which text file to load for a given day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The real puzzle input (same for both parts).
    Real,
    /// The example from the puzzle text for the given part (1 or 2).
    Example(u8),
}

fn path_for(day: u8, kind: Kind) -> PathBuf {
    let dir = PathBuf::from("inputs").join(format!("day{day:02}"));
    match kind {
        Kind::Real => dir.join("input.txt"),
        Kind::Example(part) => dir.join(format!("example{part}.txt")),
    }
}

/// Read the text for `day`. For `Example(2)`, falls back to `example1.txt`
/// when there is no separate part 2 example (many days reuse the first one).
pub fn read(day: u8, kind: Kind) -> io::Result<String> {
    let path = path_for(day, kind);
    match fs::read_to_string(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound && kind == Kind::Example(2) => {
            fs::read_to_string(path_for(day, Kind::Example(1)))
        }
        Err(e) => Err(io::Error::new(
            e.kind(),
            format!("could not read {}: {e}", path.display()),
        )),
        ok => ok,
    }
}
