//! What is known of a file: what the file system says of it, and its content.
//!
//! A later process decides with it whether a file is the one that was read. The
//! times, the size and the number of the file answer without reading it; when
//! they are different, the hash of the content does.

use std::fs::{File, Metadata};
use std::io::{self, Read};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// xxHash64 with seed 0.
/// <https://github.com/Cyan4973/xxHash/blob/dev/doc/xxhash_spec.md>
pub(crate) fn xx_hash_64(bytes: &[u8]) -> u64 {
    const P1: u64 = 0x9E37_79B1_85EB_CA87;
    const P2: u64 = 0xC2B2_AE3D_27D4_EB4F;
    const P3: u64 = 0x1656_67B1_9E37_79F9;
    const P4: u64 = 0x85EB_CA77_C2B2_AE63;
    const P5: u64 = 0x27D4_EB2F_1656_67C5;
    let round = |acc: u64, lane: u64| {
        let sum = acc.wrapping_add(lane.wrapping_mul(P2));
        sum.rotate_left(31).wrapping_mul(P1)
    };
    let (stripes, mut rest) = bytes.as_chunks::<32>();
    let mut h = if stripes.is_empty() {
        P5
    } else {
        let mut v = [P1.wrapping_add(P2), P2, 0, P1.wrapping_neg()];
        for stripe in stripes {
            for (v, lane) in v.iter_mut().zip(stripe.as_chunks::<8>().0) {
                *v = round(*v, u64::from_le_bytes(*lane));
            }
        }
        let mut h = [1, 7, 12, 18]
            .iter()
            .zip(v)
            .fold(0u64, |h, (n, v)| h.wrapping_add(v.rotate_left(*n)));
        for v in v {
            h = (h ^ round(0, v)).wrapping_mul(P1).wrapping_add(P4);
        }
        h
    };
    h = h.wrapping_add(bytes.len() as u64);
    while let Some((lane, after)) = rest.split_first_chunk::<8>() {
        h = (h ^ round(0, u64::from_le_bytes(*lane))).rotate_left(27);
        h = h.wrapping_mul(P1).wrapping_add(P4);
        rest = after;
    }
    if let Some((lane, after)) = rest.split_first_chunk::<4>() {
        h ^= u64::from(u32::from_le_bytes(*lane)).wrapping_mul(P1);
        h = h.rotate_left(23).wrapping_mul(P2).wrapping_add(P3);
        rest = after;
    }
    for b in rest {
        h = (h ^ u64::from(*b).wrapping_mul(P5))
            .rotate_left(11)
            .wrapping_mul(P1);
    }
    h = (h ^ (h >> 33)).wrapping_mul(P2);
    h = (h ^ (h >> 29)).wrapping_mul(P3);
    h ^ (h >> 32)
}

/// What is at a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Kind {
    /// Nothing.
    Missing,
    /// A file whose content was read.
    File,
    /// A file that was looked at and must be the same one, whatever it has.
    Entry,
    /// A directory. Only that it exists matters.
    Directory,
    /// A directory whose entries were listed.
    Listing,
    /// Something that cannot be compared. It always counts as changed.
    Unknown,
}

impl Kind {
    pub fn of(byte: u64) -> Option<Self> {
        use Kind::{Directory, Entry, File, Listing, Missing, Unknown};
        let all = [Missing, File, Entry, Directory, Listing, Unknown];
        all.into_iter().find(|k| *k as u64 == byte)
    }
}

/// The state of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FileState {
    pub kind: Kind,
    /// What the file system says: when the content changed, when anything of the
    /// file changed, its size and its number.
    pub stat: [u64; 4],
    /// The hash of the content of a [`Kind::File`].
    pub hash: u64,
}

/// What a check found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Check {
    Same,
    /// The content is the same, and the next check can compare this.
    Refreshed(FileState),
    Changed,
}

fn nanoseconds(time: io::Result<SystemTime>) -> u64 {
    let time = time.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
    time.map_or(0, |t| t.as_nanos() as u64)
}

#[cfg(unix)]
fn stat_of(m: &Metadata) -> [u64; 4] {
    use std::os::unix::fs::MetadataExt;
    // No program can set the second time, so that a change is always seen.
    let changed = m.ctime().wrapping_mul(1_000_000_000) + m.ctime_nsec();
    [nanoseconds(m.modified()), changed as u64, m.len(), m.ino()]
}

#[cfg(not(unix))]
fn stat_of(m: &Metadata) -> [u64; 4] {
    [
        nanoseconds(m.modified()),
        nanoseconds(m.created()),
        m.len(),
        0,
    ]
}

/// Whether a later change would have another time than `stat`: the clock of the
/// file system has steps.
fn is_settled(stat: [u64; 4]) -> bool {
    const MILLISECOND: u64 = 1_000_000;
    let last = if cfg!(unix) { stat[1] } else { stat[0] };
    let step = if last.is_multiple_of(1000 * MILLISECOND) {
        2000 * MILLISECOND
    } else if last.is_multiple_of(MILLISECOND) {
        100 * MILLISECOND
    } else if cfg!(target_os = "macos") {
        MILLISECOND / 10
    } else {
        20 * MILLISECOND
    };
    nanoseconds(Ok(SystemTime::now())) >= last.saturating_add(step)
}

impl FileState {
    pub const MISSING: FileState = FileState {
        kind: Kind::Missing,
        stat: [0; 4],
        hash: 0,
    };

    pub const UNKNOWN: FileState = FileState {
        kind: Kind::Unknown,
        ..FileState::MISSING
    };

    fn new(kind: Kind, metadata: &Metadata) -> Self {
        let stat = stat_of(metadata);
        FileState {
            kind,
            // A zeroed state is never equal to what the file system says.
            stat: if is_settled(stat) { stat } else { [0; 4] },
            hash: 0,
        }
    }

    /// What is at `path`, without reading it.
    pub fn entry(path: &Path) -> Self {
        match std::fs::metadata(path) {
            Ok(m) if m.is_dir() => FileState {
                kind: Kind::Directory,
                ..Self::MISSING
            },
            Ok(m) if m.is_file() => Self::new(Kind::Entry, &m),
            Ok(_) => Self::UNKNOWN,
            Err(_) => Self::MISSING,
        }
    }

    /// The directory at `path`. To be called before its entries are listed.
    pub fn listing(path: &Path) -> Self {
        match std::fs::metadata(path) {
            Ok(m) if m.is_dir() => Self::new(Kind::Listing, &m),
            _ => Self::entry(path),
        }
    }

    /// The state of something that was used twice.
    pub fn merge(self, other: Self) -> Self {
        if self == other {
            return self;
        }
        match (self.kind, other.kind) {
            (Kind::File, Kind::File) if self.hash == other.hash => {
                if self.stat == [0; 4] {
                    other
                } else {
                    self
                }
            }
            // The same file has the same content.
            (Kind::File, Kind::Entry) if self.stat == other.stat => other,
            (Kind::Entry, Kind::File) if self.stat == other.stat => self,
            _ => Self::UNKNOWN,
        }
    }

    /// A file that has `bytes`.
    pub fn of_file(file: &File, bytes: &[u8]) -> Self {
        match file.metadata() {
            Ok(m) if m.is_file() && m.len() == bytes.len() as u64 => FileState {
                hash: xx_hash_64(bytes),
                ..Self::new(Kind::File, &m)
            },
            _ => Self::UNKNOWN,
        }
    }

    /// Whether `path` is as it was.
    pub fn check(&self, path: &Path) -> Check {
        let now = std::fs::metadata(path);
        let is = |same: bool| if same { Check::Same } else { Check::Changed };
        match (self.kind, now) {
            (Kind::Unknown, _) => Check::Changed,
            (Kind::Missing, now) => is(now.is_err()),
            (_, Err(_)) => Check::Changed,
            (Kind::Directory, Ok(m)) => is(m.is_dir()),
            (Kind::Listing, Ok(m)) => is(m.is_dir() && stat_of(&m) == self.stat),
            (Kind::Entry, Ok(m)) => is(m.is_file() && stat_of(&m) == self.stat),
            (Kind::File, Ok(m)) if m.is_file() && stat_of(&m) == self.stat => Check::Same,
            (Kind::File, Ok(_)) => match read(path).0 {
                new if new.kind == Kind::File && new.hash == self.hash => Check::Refreshed(new),
                _ => Check::Changed,
            },
        }
    }
}

/// The content of the file at `path`, and its state before it was read.
pub(crate) fn read(path: &Path) -> (FileState, Option<Vec<u8>>) {
    let opened = File::open(path).and_then(|file| Ok((file.metadata()?, file)));
    let (metadata, mut file) = match opened {
        Ok(opened) => opened,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (FileState::MISSING, None),
        // It is there, or there is a file where its directory should be.
        Err(_) => return (FileState::entry(path), None),
    };
    if !metadata.is_file() {
        return (FileState::entry(path), None);
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize + 1);
    if file.read_to_end(&mut bytes).is_err() {
        return (FileState::UNKNOWN, None);
    }
    let state = FileState {
        hash: xx_hash_64(&bytes),
        ..FileState::new(Kind::File, &metadata)
    };
    (state, Some(bytes))
}

/// [`read`] as text. The bytes that are not UTF-8 are replaced by U+FFFD, as by
/// the official compiler, TypeScript and esbuild.
pub(crate) fn read_text(path: &Path) -> (FileState, Option<String>) {
    let (state, bytes) = read(path);
    let text = |b: Vec<u8>| {
        String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
    };
    (state, bytes.map(text))
}

#[cfg(test)]
mod tests {
    use super::{Check, FileState, Kind, is_settled, read, stat_of, xx_hash_64};
    use std::fs;
    use std::path::Path;
    use std::time::Duration;

    /// Waits until the clock of the file system goes on: up to two seconds on
    /// one that only keeps whole seconds, such as HFS+.
    fn settle(path: &Path) {
        while !is_settled(stat_of(&fs::metadata(path).unwrap())) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn hashes_as_the_specification_says() {
        assert_eq!(xx_hash_64(b""), 0xEF46_DB37_51D8_E999);
        assert_eq!(xx_hash_64(b"abc"), 0x44BC_2CF5_AD77_0999);
        // From XXH64 of xxHash 0.8.
        let text = b"Nobody inspects the spammish repetition";
        assert_eq!(xx_hash_64(text), 0xFBCE_A83C_8A37_8BF1);
    }

    #[test]
    fn tells_what_changed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a");
        let missing = read(&path).0;
        assert_eq!(missing, FileState::MISSING);
        assert_eq!(missing.check(&path), Check::Same);
        fs::write(&path, "one").unwrap();
        assert_eq!(missing.check(&path), Check::Changed);
        // Until the clock of the file system goes on, only the content tells.
        settle(&path);
        let (one, text) = read(&path);
        assert_eq!((one.kind, text.as_deref()), (Kind::File, Some(&b"one"[..])));
        let entry = FileState::entry(&path);
        assert_eq!(one.check(&path), Check::Same);
        assert_eq!(entry.check(&path), Check::Same);
        // The same size and the same time of modification.
        let time = fs::metadata(&path).unwrap().modified().unwrap();
        fs::write(&path, "two").unwrap();
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(time).unwrap();
        drop(file);
        if cfg!(unix) {
            assert_eq!(one.check(&path), Check::Changed);
            assert_eq!(entry.check(&path), Check::Changed);
        }
        fs::remove_file(&path).unwrap();
        fs::write(&path, "one").unwrap();
        assert!(matches!(one.check(&path), Check::Refreshed(_)));
        assert_eq!(entry.check(&path), Check::Changed);
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert_eq!(one.check(&path), Check::Changed);
        assert_eq!(FileState::entry(&path).check(&path), Check::Same);
        settle(&path);
        let listing = FileState::listing(&path);
        assert_eq!(listing.check(&path), Check::Same);
        fs::write(path.join("b"), "").unwrap();
        assert_eq!(listing.check(&path), Check::Changed);
        assert_eq!(FileState::UNKNOWN.check(&path), Check::Changed);
    }
}
