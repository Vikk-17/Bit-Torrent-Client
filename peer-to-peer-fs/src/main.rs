// CLI parser & Model
use clap::Parser;
use peer_to_peer_fs::models::models::{Args, Bencode};
// use peer_to_peer_fs::errors::errors::NetworError;
// use metainfo::torrent_file::FileGenerator as FG;
// use tokio;
// use peer_to_peer_fs::network::listener::{Listener, ListenerConfig};
// use tokio::io::{AsyncReadExt, AsyncWriteExt};
// use tokio::net::TcpListener;
use peer_to_peer_fs::bencode::{decoder::Decoder, encoder::Encoder};
use sha1::{Digest, Sha1};
use std::net::ToSocketAddrs;
use tokio::time::{Duration, timeout};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    // let fg = FG::new(&args.filepath)?;
    // let info = fg.construct_info()?;
    // FG::generate_torrent_file(info)?;
    // println!("Torrent file generated successfully: test.torrent");
    // Ok(())

    // Listener::start_listener().await?;
    // Ok(())

    // let lt = Listener::new();
    // println!("Listner config: {:?}", lt);
    // lt.run_listener()
    //     .await
    //     .map_err(|_| NetworError::ListenerFailed);
    // Ok(())

    // you have one torrent file decode it using serde_bencode
    // return the pathbuf
    let filename = args.filepath;
    let bytes = std::fs::read(filename)?;
    // decode it
    // move it to torrent parser module
    let decoded = Decoder::decode_dictionary(&bytes)?;
    let torrent = decoded.0;
    // Returns: (Bencode, usize)
    // println!("{:?}", torrent);
    let Bencode::Dictionary(dict) = &torrent else {
        return Err("Torrent root is not a dictionary".into());
    };

    println!("Inner Dict: {:?}", dict);

    let value = dict
        .get(b"announce".as_slice())
        .ok_or("Missing announce key")?;
    let Bencode::Bytes(url) = value else {
        return Err("Announce is not a bytes string".into());
    };
    println!("announce: {:?}", std::str::from_utf8(url)?);

    // Info hash
    let info_hash = dict.get(b"info".as_slice()).ok_or("Missing info hash")?;
    let Bencode::Dictionary(info) = info_hash else {
        return Err("Info is not a bytes string".into());
    };
    // println!("Info hash: {:?}", Sha1::digest(&info));
    // Encode the info dictionary back into bytes with encoder and hash those bytes
    let encoded = Encoder::encode_dictionary(&info);
    print!("Encoded value: {:x?}", Sha1::digest(encoded));
    // let mut tracker_url = String::new();
    // if let Bencode::Dictionary(dict) = &decoded.0 {
    //     if let Some(Bencode::Bytes(url)) = dict.get(b"announce".as_slice()) {
    //         tracker_url = String::from_utf8(url.clone())?;
    //         // println!("Tracker url: {}", tracker_url);
    //     }
    // }
    // get the tracker
    // println!("Tracker URL: {}", tracker_url);
    // let torrent = TorrentFileMetadata {
    //     announce: tracker_url,
    //     info:
    // }
    // send the request to the tracker
    // grab the response; grab the peers list

    // encode the tracker url
    // let encoded_url = String::new();
    let sock = tokio::net::UdpSocket::bind("127.0.0.0.1:0").await?;
    // let mut buf = [0; 1024];
    // loop {
    //     let (len, addr) = sock.recv_from(&mut buf).await?;
    //     println!("{:?}, {:?}", len, addr);
    // }
    // let tracker = "tracker.opentrackr.org:1337"
    //     .to_socket_addrs()?
    //     .next()
    //     .ok_or("Could not resolve tracker")?;

    let tracker = "93.158.213.92:1337".parse::<std::net::SocketAddr>()?;
    let mut packet = Vec::with_capacity(16);
    packet.extend_from_slice(&0x41727101980u64.to_be_bytes());
    packet.extend_from_slice(&0u32.to_be_bytes());
    packet.extend_from_slice(&0x12345678u32.to_be_bytes());

    sock.send_to(&packet, tracker).await?;

    let mut buf = [0u8; 1024];
    let (len, addr) = timeout(Duration::from_secs(5), sock.recv_from(&mut buf)).await??;

    println!("Received {} bytes from {}", len, addr);
    println!("Response: {:02x?}", &buf[..len]);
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
