use crate::bencode::decoder::Decoder;
use crate::is_file;
use crate::models::models::{Bencode, Info, TorrentFileMetadata, TrackerRequest};
use rand::RngExt;
use sha1::{Digest, Sha1};
use std::{fs, ops::Range, path::Path};

#[derive(Debug)]
pub struct FileParser {
    pub file_metadata: TorrentFileMetadata,
    pub info_hash: [u8; 20],
}

impl FileParser {
    pub fn parse_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if !is_file(path)? {
            return Err("Path is not a regular file".into());
        }
        let bytes = std::fs::read(path)?;
        let torrent = Decoder::decode_dictionary(&bytes)?.0;
        let Bencode::Dictionary(dict) = &torrent else {
            return Err("Torrent root is not a directory".into());
        };

        // get the announce
        let value = dict
            .get(b"announce".as_slice())
            .ok_or("Missing announce key")?;

        let Bencode::Bytes(url) = value else {
            return Err("Announce is not a bytes string".into());
        };

        let announce = String::from_utf8(url.to_vec())?;
        let info = Info {
            name: path.to_string_lossy().into_owned(),
            // for now ignore these two
            piece_length: 0,
            pieces: vec![],
            length: fs::metadata(path)?.len(),
        };
        let info_range = Self::extact_info_range(&bytes)?;
        let raw_info = &bytes[info_range];
        let info_hash: [u8; 20] = Sha1::digest(raw_info).into();

        let file_metadata = TorrentFileMetadata { announce, info };

        Ok(Self {
            file_metadata,
            info_hash,
        })
    }

    /// Generate peer id
    fn generate_peer_id() -> [u8; 20] {
        let mut peer_id = [0u8; 20];
        // first 8 bytes should be: b"-RT0001-"
        peer_id[..8].copy_from_slice(b"-RT0001-");
        // remaining: any random bytes, could be ascii or anything
        rand::rng().fill(&mut peer_id[8..]);
        peer_id

        // println!("Peer id: {:?}", hex::encode(peer_id));
        // println!("Peer id: {:?}", String::from_utf8_lossy(&peer_id));
    }

    pub fn build_request(&self) -> Result<TrackerRequest, Box<dyn std::error::Error>> {
        let request = TrackerRequest {
            info_hash: self.info_hash,
            peer_id: Self::generate_peer_id(),
            port: 6881,
            uploaded: 0,
            downloaded: 0,
            left: self.file_metadata.info.length,
            compact: 1,
        };
        Ok(request)
    }

    fn extact_info_range(bytes: &[u8]) -> Result<Range<usize>, Box<dyn std::error::Error>> {
        if bytes.is_empty() || bytes[0] != b'd' {
            return Err("Torrent root is not a directory".into());
        }

        let mut cursor = 1;
        while cursor < bytes.len() {
            if bytes[cursor] == b'e' {
                break;
            }

            // announce -> url
            let (key, consumed) = Decoder::decode_string(&bytes[cursor..])?;
            let key = match key {
                Bencode::Bytes(key) => key,
                _ => return Err("Invalid dictionary key".into()),
            };
            // advance cursor
            cursor += consumed;

            let value_start = cursor;
            let (_, consumed) = Decoder::decode(&bytes[cursor..])?;
            // advance cursor
            let value_end = cursor + consumed;

            if key == b"info" {
                return Ok(value_start..value_end);
            }
            // advance cursor
            cursor += consumed;
        }
        Err("Missing info dictionary".into())
    }

    fn percent_encoded(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("%{:02X}", byte)).collect()
    }

    // HTTP Request
    pub async fn send_http_request(&self) -> Result<(), Box<dyn std::error::Error>> {
        let request = self.build_request()?;
        let encoded_hash = Self::percent_encoded(&request.info_hash);
        let encoded_peer_id = Self::percent_encoded(&request.peer_id);

        let url = format!(
            "{}?info_hash={}&peer_id={}&port={}&uploaded={}&downloaded={}&left={}&compact={}",
            self.file_metadata.announce,
            encoded_hash,
            encoded_peer_id,
            request.port,
            request.uploaded,
            request.downloaded,
            request.left,
            request.compact,
        );
        println!("URL: {:?}", url);
        let response = reqwest::get(url).await?.text().await?;
        println!("Response: {:#?}", response);
        Ok(())
    }

    // TODO: UDP announce
    // pub async fn send_udp_request(&self) -> Result<(), Box<dyn std::error::Error>> {
    //
    // }
}
