//! Filesystem access, rooted at a directory.
//!
//! The Zig wrapper kept a global `std.Io` and worked on relative paths. A
//! `FsRoot` carries the directory explicitly, and every failure mode is a
//! variant of its own error type.

use std::fmt;

use dcn_base::bytes::BytePayload;
use dcn_base::bytes::ByteString;
use dcn_base::measures::ByteLength;

/// A directory that relative paths are resolved against.
pub struct FsRoot {
    pub directory: std::path::PathBuf,
}

impl FsRoot {
    pub fn at(directory: impl Into<std::path::PathBuf>) -> FsRoot {
        FsRoot {
            directory: directory.into(),
        }
    }

    pub fn current_working_directory() -> FsRoot {
        FsRoot {
            directory: std::path::PathBuf::from("."),
        }
    }

    /// Joins `relative` onto the root, dropping `.` components so that `.` and
    /// an empty path both mean "the root itself".
    pub fn resolve(&self, relative: &str) -> std::path::PathBuf {
        let mut path = self.directory.clone();
        for component in std::path::Path::new(relative).components() {
            match component {
                std::path::Component::CurDir => {}
                other => path.push(other.as_os_str()),
            }
        }
        path
    }

    pub fn resolve_path(&self, relative: &std::path::Path) -> std::path::PathBuf {
        self.directory.join(relative)
    }

    /// Creates the directory, treating an existing one as success, exactly as
    /// the Zig `makeDir` helper did.
    pub fn make_directory(
        &self,
        relative: &str,
    ) -> std::result::Result<(), FileSystemError> {
        let path = self.resolve(relative);
        match std::fs::create_dir_all(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
            Err(error) => Err(FileSystemError::from_io(&path, &error)),
        }
    }

    pub fn write_bytes(
        &self,
        relative: &str,
        payload: &BytePayload,
    ) -> std::result::Result<(), FileSystemError> {
        let path = self.resolve(relative);
        match std::fs::write(&path, payload.as_slice()) {
            Ok(()) => Ok(()),
            Err(error) => Err(FileSystemError::from_io(&path, &error)),
        }
    }

    pub fn write_text(
        &self,
        relative: &str,
        text: &str,
    ) -> std::result::Result<(), FileSystemError> {
        self.write_bytes(relative, &BytePayload::from_slice(text.as_bytes()))
    }

    /// Reads at most `max_size` bytes. `Ok(None)` means the file is absent,
    /// which is a normal outcome for the task persistence scanner.
    pub fn read_bytes_optional(
        &self,
        relative: &str,
        max_size: ByteLength,
    ) -> std::result::Result<Option<BytePayload>, FileSystemError> {
        let path = self.resolve(relative);
        let metadata = match std::fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(FileSystemError::from_io(&path, &error)),
        };
        if metadata.len() > max_size.as_u64() {
            return Err(FileSystemError::TooLarge {
                path: path.to_string_lossy().into_owned(),
                limit: max_size.as_usize(),
            });
        }
        let mut payload = BytePayload::empty();
        match std::fs::read(&path) {
            Ok(bytes) => {
                payload.bytes = bytes;
                Ok(Some(payload))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(FileSystemError::from_io(&path, &error)),
        }
    }

    /// Reads a UTF-8 file, failing when it is missing.
    pub fn read_text(
        &self,
        relative: &str,
        max_size: ByteLength,
    ) -> std::result::Result<String, FileSystemError> {
        let path = self.resolve(relative);
        let payload = self
            .read_bytes_optional(relative, max_size)?
            .ok_or_else(|| FileSystemError::NotFound {
                path: path.to_string_lossy().into_owned(),
            })?;
        Ok(String::from_utf8_lossy(payload.as_slice()).into_owned())
    }

    pub fn delete_file(&self, relative: &str) -> std::result::Result<(), FileSystemError> {
        let path = self.resolve(relative);
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(FileSystemError::from_io(&path, &error)),
        }
    }

    pub fn exists(&self, relative: &str) -> bool {
        self.resolve(relative).exists()
    }

    /// Lists one directory level. A missing directory yields an empty listing,
    /// matching the persistence loader's tolerance.
    pub fn list_directory(
        &self,
        relative: &str,
    ) -> std::result::Result<DirectoryListing, FileSystemError> {
        let path = self.resolve(relative);
        let reader = match std::fs::read_dir(&path) {
            Ok(reader) => reader,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(DirectoryListing::empty())
            }
            Err(error) => return Err(FileSystemError::from_io(&path, &error)),
        };
        let mut entries: Vec<DirectoryEntry> = Vec::new();
        for entry in reader {
            match entry {
                Ok(dir_entry) => {
                    let kind = match dir_entry.file_type() {
                        Ok(file_type) if file_type.is_file() => EntryKind::File,
                        Ok(file_type) if file_type.is_dir() => EntryKind::Directory,
                        Ok(_) => EntryKind::Other,
                        Err(_) => EntryKind::Other,
                    };
                    entries.push(DirectoryEntry {
                        name: ByteString::from_text(
                            dir_entry.file_name().to_string_lossy().as_ref(),
                        ),
                        kind,
                    });
                }
                Err(error) => {
                    return Err(FileSystemError::from_io(&path, &error));
                }
            }
        }
        entries.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(DirectoryListing { entries })
    }

    /// Reads a `/proc` style pseudo file, returning `None` instead of failing
    /// when it is unavailable.
    pub fn read_pseudo_file(&self, absolute_path: &str) -> Option<String> {
        std::fs::read_to_string(absolute_path).ok()
    }
}

impl fmt::Debug for FsRoot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FsRoot")
            .field("directory", &self.directory)
            .finish()
    }
}

impl Clone for FsRoot {
    fn clone(&self) -> Self {
        FsRoot {
            directory: self.directory.clone(),
        }
    }
}

impl PartialEq for FsRoot {
    fn eq(&self, other: &Self) -> bool {
        self.directory == other.directory
    }
}

impl Eq for FsRoot {}

impl std::hash::Hash for FsRoot {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.directory.hash(state);
    }
}

impl Default for FsRoot {
    fn default() -> Self {
        FsRoot::current_working_directory()
    }
}

/// One directory entry.
pub struct DirectoryEntry {
    pub name: ByteString,
    pub kind: EntryKind,
}

impl fmt::Debug for DirectoryEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirectoryEntry")
            .field("name", &self.name)
            .field("kind", &self.kind)
            .finish()
    }
}

impl Clone for DirectoryEntry {
    fn clone(&self) -> Self {
        DirectoryEntry {
            name: self.name.clone(),
            kind: self.kind,
        }
    }
}

impl PartialEq for DirectoryEntry {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.kind == other.kind
    }
}

impl Eq for DirectoryEntry {}

impl std::hash::Hash for DirectoryEntry {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.kind.hash(state);
    }
}

impl Default for DirectoryEntry {
    fn default() -> Self {
        DirectoryEntry {
            name: ByteString::default(),
            kind: EntryKind::Other,
        }
    }
}

/// What a directory entry points at.
pub enum EntryKind {
    File,
    Directory,
    Other,
}

impl EntryKind {
    pub fn is_file(self) -> bool {
        matches!(self, EntryKind::File)
    }

    pub fn is_directory(self) -> bool {
        matches!(self, EntryKind::Directory)
    }
}

impl fmt::Debug for EntryKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EntryKind::File => write!(f, "EntryKind::File"),
            EntryKind::Directory => write!(f, "EntryKind::Directory"),
            EntryKind::Other => write!(f, "EntryKind::Other"),
        }
    }
}

impl Clone for EntryKind {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for EntryKind {}

impl PartialEq for EntryKind {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

impl Eq for EntryKind {}

impl std::hash::Hash for EntryKind {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            EntryKind::File => 0u8.hash(state),
            EntryKind::Directory => 1u8.hash(state),
            EntryKind::Other => 2u8.hash(state),
        }
    }
}

impl Default for EntryKind {
    fn default() -> Self {
        EntryKind::Other
    }
}

/// The result of listing a directory.
pub struct DirectoryListing {
    pub entries: Vec<DirectoryEntry>,
}

impl DirectoryListing {
    pub fn empty() -> DirectoryListing {
        DirectoryListing {
            entries: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, DirectoryEntry> {
        self.entries.iter()
    }

    pub fn file_names(&self) -> Vec<ByteString> {
        self.entries
            .iter()
            .filter(|entry| entry.kind.is_file())
            .map(|entry| entry.name.clone())
            .collect()
    }
}

impl fmt::Debug for DirectoryListing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.entries.iter()).finish()
    }
}

impl Clone for DirectoryListing {
    fn clone(&self) -> Self {
        DirectoryListing {
            entries: self.entries.clone(),
        }
    }
}

impl PartialEq for DirectoryListing {
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

impl Eq for DirectoryListing {}

impl std::hash::Hash for DirectoryListing {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.entries.hash(state);
    }
}

impl Default for DirectoryListing {
    fn default() -> Self {
        DirectoryListing::empty()
    }
}

/// A filesystem failure, with the offending path attached.
pub enum FileSystemError {
    NotFound { path: String },
    AlreadyExists { path: String },
    PermissionDenied { path: String },
    TooLarge { path: String, limit: usize },
    Io { path: String, message: String },
}

impl FileSystemError {
    pub fn from_io(path: &std::path::Path, error: &std::io::Error) -> FileSystemError {
        let rendered = path.to_string_lossy().into_owned();
        match error.kind() {
            std::io::ErrorKind::NotFound => FileSystemError::NotFound { path: rendered },
            std::io::ErrorKind::AlreadyExists => FileSystemError::AlreadyExists { path: rendered },
            std::io::ErrorKind::PermissionDenied => {
                FileSystemError::PermissionDenied { path: rendered }
            }
            _ => FileSystemError::Io {
                path: rendered,
                message: error.to_string(),
            },
        }
    }

    pub fn message(&self) -> String {
        match self {
            FileSystemError::NotFound { path } => format!("no such file: {}", path),
            FileSystemError::AlreadyExists { path } => format!("already exists: {}", path),
            FileSystemError::PermissionDenied { path } => {
                format!("permission denied: {}", path)
            }
            FileSystemError::TooLarge { path, limit } => {
                format!("{} is larger than the {} byte limit", path, limit)
            }
            FileSystemError::Io { path, message } => format!("{}: {}", path, message),
        }
    }
}

impl fmt::Debug for FileSystemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FileSystemError({:?})", self.message())
    }
}

impl fmt::Display for FileSystemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for FileSystemError {
    fn clone(&self) -> Self {
        match self {
            FileSystemError::NotFound { path } => FileSystemError::NotFound { path: path.clone() },
            FileSystemError::AlreadyExists { path } => {
                FileSystemError::AlreadyExists { path: path.clone() }
            }
            FileSystemError::PermissionDenied { path } => {
                FileSystemError::PermissionDenied { path: path.clone() }
            }
            FileSystemError::TooLarge { path, limit } => FileSystemError::TooLarge {
                path: path.clone(),
                limit: *limit,
            },
            FileSystemError::Io { path, message } => FileSystemError::Io {
                path: path.clone(),
                message: message.clone(),
            },
        }
    }
}

impl PartialEq for FileSystemError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for FileSystemError {}

impl std::hash::Hash for FileSystemError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for FileSystemError {
    fn default() -> Self {
        FileSystemError::NotFound {
            path: String::new(),
        }
    }
}

impl std::error::Error for FileSystemError {}

#[cfg(test)]
mod tests {
    use super::DirectoryListing;
    use super::EntryKind;
    use super::FileSystemError;
    use super::FsRoot;
    use dcn_base::bytes::BytePayload;
    use dcn_base::measures::ByteLength;

    fn scratch_directory(name: &str) -> FsRoot {
        let path = std::env::temp_dir().join(format!("dcn-runtime-test-{}", name));
        let _ = std::fs::remove_dir_all(&path);
        FsRoot::at(path)
    }

    #[test]
    fn write_read_and_delete_round_trip() {
        let root = scratch_directory("round-trip");
        root.make_directory(".").unwrap();
        root.write_bytes("task_1.json", &BytePayload::from_slice(b"{\"id\":\"1\"}"))
            .unwrap();
        let read = root
            .read_bytes_optional("task_1.json", ByteLength::new(4096))
            .unwrap()
            .unwrap();
        assert_eq!(read.as_slice(), b"{\"id\":\"1\"}");
        root.delete_file("task_1.json").unwrap();
        assert!(!root.exists("task_1.json"));
        // Deleting an absent file is not an error, as in the Zig wrapper.
        root.delete_file("task_1.json").unwrap();
    }

    #[test]
    fn missing_files_report_absence_not_failure() {
        let root = scratch_directory("missing");
        let outcome = root
            .read_bytes_optional("nope.json", ByteLength::new(16))
            .unwrap();
        assert!(outcome.is_none());
        let text_outcome = root.read_text("nope.json", ByteLength::new(16));
        assert_eq!(
            text_outcome.unwrap_err(),
            FileSystemError::NotFound {
                path: root.resolve("nope.json").to_string_lossy().into_owned()
            }
        );
    }

    #[test]
    fn oversized_files_are_refused() {
        let root = scratch_directory("oversized");
        root.make_directory(".").unwrap();
        root.write_text("big.json", "0123456789").unwrap();
        let outcome = root.read_bytes_optional("big.json", ByteLength::new(4));
        assert!(matches!(outcome, Err(FileSystemError::TooLarge { .. })));
    }

    #[test]
    fn listings_are_sorted_and_typed() {
        let root = scratch_directory("listing");
        root.make_directory(".").unwrap();
        root.make_directory("nested").unwrap();
        root.write_text("task_b.json", "b").unwrap();
        root.write_text("task_a.json", "a").unwrap();
        let listing = root.list_directory(".").unwrap();
        let names: Vec<String> = listing
            .iter()
            .map(|entry| entry.name.as_text().into_owned())
            .collect();
        assert_eq!(names, vec!["nested", "task_a.json", "task_b.json"]);
        assert_eq!(listing.file_names().len(), 2);
        let directory_entry = listing
            .iter()
            .find(|entry| entry.name.as_text() == "nested")
            .unwrap();
        assert_eq!(directory_entry.kind, EntryKind::Directory);
        assert_eq!(DirectoryListing::empty().len(), 0);
    }
}
