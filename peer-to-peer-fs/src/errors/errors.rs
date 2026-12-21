#[derive(Debug)]
pub enum DecodeError {
    InvalidInteger,
    InvalidDelimeter,
    InvalidString,
    InvalidBencode,
}

#[derive(Debug)]
pub enum NetworError {
    FailedConnection,
    ListenerFailed,
}
