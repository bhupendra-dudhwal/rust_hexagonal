use tokio::net::TcpStream;
use anyhow::Result;

pub trait TcpClient{
    async fn send(&self, paylod: &[u8]) -> Result<Vec<u8>>;
}

pub struct TokioTcpClient{
    addr:String,
}