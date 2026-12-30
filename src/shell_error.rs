use thiserror::Error;

#[derive(Debug, Error)]
pub enum ShellError {
    #[error("{0}: command not found")]
    CommandNotFound(String),

    #[error("cat: {path}: No such file or directory")]
    FileNotFound { path: String },

    #[error("cd: {path}: No such file or directory")]
    DirectoryNotFound { path: String },

    #[error("HOME is not defined in the environment.")]
    HomeNotSet,

    #[error("cd: missing argument")]
    MissingCdArgument,

    #[error("complete: {0}: no completion specification")]
    MissingCompleteArgument(String),

    #[error("{message}")]
    ExecutableFailed { message: String },

    #[error("declare: {0}: not found")]
    DeclareNotFound(String),

    #[error(r"declare: `{0}={1}': not a valid identifier")]
    InvalidName(String, String),
    
    #[error("file name not specified")]
    FileNameNotSpecified,

    #[error(transparent)]
    Io(#[from] std::io::Error),
}