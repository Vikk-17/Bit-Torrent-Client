// use tokio::io::{AsyncReadExt, AsyncWriteExt};
// use tokio::net::TcpListener;
use bit_torrent_client::{
    // bencode::{decoder::Decoder, encoder::Encoder},
    metainfo::torrent_parser::FileParser,
    models::models::Args,
};
use clap::Parser;
// use sha1::{Digest, Sha1};
// use std::net::ToSocketAddrs;
// use tokio::time::{Duration, timeout};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    // torrent parser testing: status: working
    let filepath = args.filepath;
    let parser = FileParser::parse_file(&filepath)?;
    let request = FileParser::build_request(&parser)?;
    let response = FileParser::send_http_request(&parser).await?;

    Ok(())
}

// use hex;
// pub fn encode_url(url: &[u8; 20]) -> String {
//     let mut encoded_url = String::new();
//     for byte in url {
//         encoded_url.push('%');
//         encoded_url.push_str(&hex::encode(byte));
//     }
//     encoded_url
// }
//
// let encoded_url = String::new();
// let sock = tokio::net::UdpSocket::bind("127.0.0.0.1:0").await?;
// let mut buf = [0; 1024];
// loop {
//     let (len, addr) = sock.recv_from(&mut buf).await?;
//     println!("{:?}, {:?}", len, addr);
// }
// let tracker = "tracker.opentrackr.org:1337"
//     .to_socket_addrs()?
//     .next()
//     .ok_or("Could not resolve tracker")?;

// let tracker = "93.158.213.92:1337".parse::<std::net::SocketAddr>()?;
// let mut packet = Vec::with_capacity(16);
// packet.extend_from_slice(&0x41727101980u64.to_be_bytes());
// packet.extend_from_slice(&0u32.to_be_bytes());
// packet.extend_from_slice(&0x12345678u32.to_be_bytes());

// sock.send_to(&packet, tracker).await?;
//
// let mut buf = [0u8; 1024];
// let (len, addr) = timeout(Duration::from_secs(5), sock.recv_from(&mut buf)).await??;
//
// println!("Received {} bytes from {}", len, addr);
// println!("Response: {:02x?}", &buf[..len]);
