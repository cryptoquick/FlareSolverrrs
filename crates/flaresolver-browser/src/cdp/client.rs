use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpStream;
use tokio::sync::{oneshot, Mutex};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::cdp::protocol::CDP_METHODS;
use crate::error::{Error, ErrorKind, Result};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub struct CdpClient {
    sink: Mutex<futures_util::stream::SplitSink<Ws, Message>>,
    pending: Mutex<HashMap<u64, oneshot::Sender<Value>>>,
    next_id: AtomicU64,
}

impl CdpClient {
    pub async fn connect(ws_url: &str) -> Result<Arc<Self>> {
        let (ws, _) = tokio_tungstenite::connect_async(ws_url)
            .await
            .map_err(|e| Error::new(ErrorKind::Cdp, e.to_string()))?;
        let (sink, mut stream) = ws.split();
        let client = Arc::new(Self {
            sink: Mutex::new(sink),
            pending: Mutex::new(HashMap::new()),
            next_id: AtomicU64::new(1),
        });
        let reader = client.clone();
        tokio::spawn(async move {
            while let Some(msg) = stream.next().await {
                let Ok(msg) = msg else { break };
                match msg {
                    Message::Ping(p) => {
                        let _ = reader.sink.lock().await.send(Message::Pong(p)).await;
                    }
                    Message::Text(t) => {
                        let Ok(v) = serde_json::from_str::<Value>(t.as_str()) else {
                            continue;
                        };
                        if let Some(id) = v.get("id").and_then(|i| i.as_u64()) {
                            if let Some(tx) = reader.pending.lock().await.remove(&id) {
                                let _ = tx.send(v);
                            }
                        }
                    }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
        });
        Ok(client)
    }

    pub async fn call(
        &self,
        method: &str,
        params: Value,
        session_id: Option<&str>,
    ) -> Result<Value> {
        if !CDP_METHODS.contains(&method) {
            return Err(Error::new(
                ErrorKind::Cdp,
                format!("method {method} is not on the trimmed protocol list"),
            ));
        }
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let mut msg = json!({
            "id": id,
            "method": method,
            "params": params,
        });
        if let Some(sid) = session_id {
            msg["sessionId"] = json!(sid);
        }
        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id, tx);
        let text = serde_json::to_string(&msg)?;
        self.sink
            .lock()
            .await
            .send(Message::Text(text.into()))
            .await
            .map_err(|e| Error::new(ErrorKind::Cdp, e.to_string()))?;
        let resp = tokio::time::timeout(Duration::from_secs(30), rx)
            .await
            .map_err(|_| Error::new(ErrorKind::Timeout, format!("CDP timeout on {method}")))?
            .map_err(|_| Error::new(ErrorKind::Cdp, format!("CDP closed on {method}")))?;
        if let Some(err) = resp.get("error") {
            return Err(Error::new(ErrorKind::Cdp, err.to_string()));
        }
        Ok(resp.get("result").cloned().unwrap_or(Value::Null))
    }
}

pub async fn wait_devtools_active_port(
    user_data_dir: &std::path::Path,
    timeout: Duration,
) -> Result<(u16, String)> {
    let path = user_data_dir.join("DevToolsActivePort");
    let start = tokio::time::Instant::now();
    loop {
        if start.elapsed() > timeout {
            return Err(Error::new(
                ErrorKind::Timeout,
                "timed out waiting for DevToolsActivePort",
            ));
        }
        if let Ok(s) = tokio::fs::read_to_string(&path).await {
            let mut lines = s.lines();
            if let (Some(port), Some(ws_path)) = (lines.next(), lines.next()) {
                if let Ok(p) = port.trim().parse::<u16>() {
                    if p > 0 {
                        return Ok((p, ws_path.trim().to_string()));
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
