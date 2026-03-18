/// Describes different issues that can occur in a submitted file path.
/// E.g., the file might not exist or might be of the wrong type.
#[derive(Debug)]
pub enum FileError {
    CannotBeEmpty,
    NotAFile(String),
    InvalidFileType(String),
    FileNotFound(String),
    FileDetectionFailed(String),
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            FileError::CannotBeEmpty => write!(f, "The path cannot be missing."),
            FileError::NotAFile(path) => write!(f, "The submitted path does not point to a file: {}", path),
            FileError::InvalidFileType(file) => write!(f, "The submitted filetype is not supported: {}", file),
            FileError::FileNotFound(path) => write!(f, "The submitted file was not found: {}", path),
            FileError::FileDetectionFailed(error) => write!(f, "The try_exists function failed : {}", error),
        }
    }
}

impl std::error::Error for FileError {}

#[derive(Debug)]
pub enum DatabaseError {
    EntryDoesNotExist(String),
    EntryExists(String),
    QueryError(String),
    FileError(String),
    IOError(String),
    UnkownCategory(String),
}

impl std::fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            DatabaseError::EntryDoesNotExist(name) => write!(f, "A SoundDefinition with the submitted name does not exist: {}", name),
            DatabaseError::EntryExists(name) => write!(f, "A SoundDefinition with the submitted name already exists: {}", name),
            DatabaseError::QueryError(error) => write!(f, "A SQL query resulted in an error: {}", error),
            DatabaseError::FileError(file) => write!(f, "A submitted file was invalid: {}", file),
            DatabaseError::IOError(error) => write!(f, "A file operation triggered an error: {}", error),
            DatabaseError::UnkownCategory(category) => write!(f, "A submitted category has no entries: {}", category),
        }
    }
}

impl std::error::Error for DatabaseError {}