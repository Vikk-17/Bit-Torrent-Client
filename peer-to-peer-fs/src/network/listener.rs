use crate::errors::errors::NetworError;
use std::sync::Arc;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    signal,
    sync::{OwnedSemaphorePermit, Semaphore},
};

#[derive(Debug, Clone)]
pub struct ListenerConfig {
    host: String,
    port: u16,
    max_connection: usize,
}

impl Default for ListenerConfig {
    fn default() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 8080,
            max_connection: 2,
        }
    }
}

#[derive(Debug, Default)]
pub struct Listener {
    config: ListenerConfig,
}

impl Listener {
    /// Construct Listener with config
    /// Initialize with values
    pub fn new() -> Self {
        // takes default value if not overrides
        // for now let's take default value
        Self {
            config: ListenerConfig {
                ..Default::default()
            },
        }
    }

    pub async fn handle_peer(mut socket: TcpStream, _permit: OwnedSemaphorePermit) {
        let mut buf = [0; 1024];
        // read each bytes
        loop {
            let n = match socket.read(&mut buf).await {
                Ok(0) => return,
                Ok(n) => n,
                Err(e) => {
                    eprintln!("Failed to read from the socket: err: {:?}", e);
                    return;
                }
            };
            // and write the same for testing
            if let Err(e) = socket.write_all(&mut buf[0..n]).await {
                eprintln!("Failed to write into the socket: err: {:?}", e);
                return;
            }
        }
    }

    pub async fn run_listener(&self) -> Result<(), NetworError> {
        let listener_address = format!("{}:{}", self.config.host, self.config.port);
        let semaphore = Arc::new(Semaphore::new(self.config.max_connection));
        println!("Listener address: {:?}", listener_address);
        let listener = TcpListener::bind(listener_address)
            .await
            .map_err(|_| NetworError::FailedConnection)?;

        loop {
            // let permit = semaphore.clone().acquire_owned().await.unwrap();
            // waits on multiple async computation
            // returns when a single computation completes
            tokio::select! {
                // either get the connection or shutdown
                result = semaphore.clone().acquire_owned() => {
                    let permit = result.unwrap();
                    // grab the connection and hold one for permit
                    // not await: cause we are already using tokio::select! that does the job

                    tokio::select! {
                        res = listener.accept() => {
                            let (socket, addr) = res
                                .map_err(|_| NetworError::ListenerFailed)?;
                            println!("Accepted Peer: {}", addr);
                            tokio::spawn(async move {
                                // while in thread we need to acuire for each thread
                                // let value = permit.clone().acquire_owned().await.unwrap();
                                // println!("Does have the permit: {:?}", permit);
                                println!("Handler Started");
                                Self::handle_peer(socket, permit).await;
                            });
                        }

                        res = signal::ctrl_c() => {
                            match res {
                                Ok(()) => {
                                    println!("Inner Shutdown signal received!");
                                    break Ok(());
                                }
                                Err(err) => {
                                    eprintln!("Unable to listen for shutdown signal: {}", err);
                                    break Err(NetworError::ListenerFailed);
                                }
                            }
                        }
                    }
                }
                // shutdown signal
                // coming to this block
                // on shutdown signal getting the println statetment
                result = signal::ctrl_c() => {
                    match result {
                        Ok(()) => {
                            println!("Shutdown signal received!");
                            break Ok(());
                        }
                        Err(err) => {
                            eprintln!("Unable to listen for shutdown signal: {}", err);
                            break Ok(());
                        }
                    }
                }
            }
        }
    }
}
