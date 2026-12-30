use thiserror::Error;

#[derive(Debug, Error)]
pub enum DecodeError {
    #[error("Invalid bencode integer")]
    InvalidInteger,
    #[error("Invalid bencode Delimeter")]
    InvalidDelimeter,
    #[error("Invalid bencode string")]
    InvalidString,
    #[error("Invalid bencode")]
    InvalidBencode,
}

#[derive(Debug)]
pub enum NetworError {
    FailedConnection,
    ListenerFailed,
}
