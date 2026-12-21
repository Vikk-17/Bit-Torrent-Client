use peer_to_peer_fs::errors::errors::NetworError;
// use clap::Parser;
// use metainfo::torrent_file::FileGenerator as FG;
// use models::models::Args;
// use tokio;
use peer_to_peer_fs::network::listener::{Listener, ListenerConfig};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), NetworError> {
    // let args = Args::parse();
    // let fg = FG::new(&args.filepath)?;
    // let info = fg.construct_info()?;
    // FG::generate_torrent_file(info)?;
    // println!("Torrent file generated successfully: test.torrent");
    // Ok(())

    // Listener::start_listener().await?;
    // Ok(())

    let lt = Listener::new();
    println!("Listner config: {:?}", lt);
    lt.run_listener()
        .await
        .map_err(|_| NetworError::ListenerFailed);
    Ok(())
}
