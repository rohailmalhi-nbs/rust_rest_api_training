//! Server configuration management

use std::env::var;
use dotenvy::dotenv;
use std::net::SocketAddr;

/// Server configuration
pub struct Config {
    pub host: String,
    pub port: u16
}

impl Config{
    /// Load configuration from environment variables
    pub fn from_env() -> Self {
        dotenv().ok();
        let host: String = var("SERVER_HOST")
                    .unwrap_or_else(|_| "127.0.0.1".into());
        
        let port: u16 = var("SERVER_PORT")
                        .unwrap_or_else(|_| "3000".into())
                        .parse()
                        .unwrap();
        Self { host, port}
    }

    /// Convert to socket address
    pub fn socket_addr(&self)-> SocketAddr{
        // Converting IP address in to array of u8
        let host_ip:[u8; 4] = self.host.split('.')
                                .map(|x| x.parse::<u8>().unwrap())
                                .collect::<Vec<u8>>()
                                .try_into()
                                .unwrap();
        SocketAddr::from((host_ip, self.port))
    }
}