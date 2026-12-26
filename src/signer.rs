use serde_json::Value;
use std::path::PathBuf;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};

#[derive(Clone)]
pub struct SignerClient {
    socket_path: PathBuf,
}

impl SignerClient {
    pub fn new(socket_path: PathBuf) -> Self {
        Self { socket_path }
    }

    async fn request(&self, payload: &Value) -> Result<Value, String> {
        let mut stream = UnixStream::connect(&self.socket_path)
            .await
            .map_err(|e| format!("signer socket unavailable: {e}"))?;
        let mut encoded = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
        encoded.push(b'\n');
        stream
            .write_all(&encoded)
            .await
            .map_err(|e| format!("signer request write failed: {e}"))?;
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .await
            .map_err(|e| format!("signer response read failed: {e}"))?;
        if line.len() > 120_000 {
            return Err("signer response exceeded limit".into());
        }
        serde_json::from_str(&line).map_err(|e| format!("invalid signer response: {e}"))
    }

    pub async fn status(&self) -> Result<Value, String> {
        self.request(&serde_json::json!({"command":"status"})).await
    }

    pub async fn sign(&self, intent: &Value, transaction_xdr: &str) -> Result<Value, String> {
        self.request(&serde_json::json!({"command":"sign","network":"mainnet","intent":intent,"transaction_xdr":transaction_xdr})).await
    }
}
