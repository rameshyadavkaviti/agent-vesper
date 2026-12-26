use serde_json::Value;
use std::{path::PathBuf, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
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
        tokio::time::timeout(Duration::from_secs(10), async {
            let mut stream = UnixStream::connect(&self.socket_path)
                .await
                .map_err(|e| format!("signer socket unavailable: {e}"))?;
            let mut encoded = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
            if encoded.len() > 120_000 {
                return Err("signer request exceeded limit".into());
            }
            encoded.push(b'\n');
            stream
                .write_all(&encoded)
                .await
                .map_err(|e| format!("signer request write failed: {e}"))?;
            let reader = BufReader::new(stream);
            let mut limited = reader.take(120_001);
            let mut line = Vec::new();
            limited
                .read_until(b'\n', &mut line)
                .await
                .map_err(|e| format!("signer response read failed: {e}"))?;
            if line.len() > 120_000 || !line.ends_with(b"\n") {
                return Err("signer response exceeded limit or was incomplete".into());
            }
            serde_json::from_slice(&line).map_err(|e| format!("invalid signer response: {e}"))
        })
        .await
        .map_err(|_| "signer request timed out".to_string())?
    }

    pub async fn status(&self) -> Result<Value, String> {
        self.request(&serde_json::json!({"command":"status"})).await
    }

    pub async fn sign(&self, intent: &Value, transaction_xdr: &str) -> Result<Value, String> {
        self.request(&serde_json::json!({
            "command":"sign",
            "network":"mainnet",
            "intent":intent,
            "transaction_xdr":transaction_xdr
        }))
        .await
    }
}
