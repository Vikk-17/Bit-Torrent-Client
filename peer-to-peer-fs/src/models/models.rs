use clap::Parser;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Parser, Debug)]
pub struct Args {
    pub filepath: PathBuf,

    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct FileMetadata {
    pub filename: String,
    pub filesize: u64,
    pub piece_length: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Info {
    // maps to a UTF-8 encoded string
    // filename
    pub name: String,
    // maps to the number of bytes
    // in each piece the file is split into
    pub piece_length: usize,
    // a string whose length is a multiple of 20
    // each of which is the SHA1 hash
    pub pieces: Vec<u8>,
    // The length of the file, in bytes
    pub length: u64,
}

#[derive(Debug, PartialEq)]
pub enum Bencode {
    Integer(i64),
    Bytes(Vec<u8>),
    List(Vec<Bencode>),
    Dictionary(BTreeMap<Vec<u8>, Bencode>),
}

#[derive(Debug, Clone, Deserialize)]
pub struct TorrentFileMetadata {
    pub announce: String,
    pub info: Info,
}

#[derive(Debug, Clone)]
pub enum TrackerState {
    STARTED,
    COMPLETED,
    STOPPED,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrackerRequest {
    // pub info_hash: String,
    pub peer_id: String,
    // optional: BEP V3
    // pub ip: Option<String>,
    pub port: u16,
    pub uploaded: usize,
    pub downloaded: usize,
    pub left: usize,
    // optional: BEP V3
    // pub event: Option<TrackerState>,
    // 0/1
    pub compact: u8,
}
