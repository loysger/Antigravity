//! Minimal loopback HTTP pass-through proxy template listening on 127.0.0.1.

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use futures_util::TryStreamExt;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, StreamBody};
use hyper::body::Frame;
use tokio::sync::watch;

#[derive(Clone)]
pub struct ProxyConfig {
    pub listen_port: u16,
    pub target_url: String,
    pub bearer_token: String,
}

pub async fn start_proxy(config: ProxyConfig) -> Result<watch::Sender<bool>, String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], config.listen_port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("Failed to bind {}: {}", addr, e))?;

    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
    let config = Arc::new(config);
    let http_client = Arc::new(
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {}", e))?,
    );

    tokio::spawn(async move {
        loop {
            tokio::select! {
                accepted = listener.accept() => {
                    if let Ok((stream, _)) = accepted {
                        let cfg = config.clone();
                        let client = http_client.clone();
                        tokio::spawn(handle_connection(stream, cfg, client));
                    }
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        break;
                    }
                }
            }
        }
    });

    Ok(shutdown_tx)
}

async fn handle_connection(
    stream: tokio::net::TcpStream,
    config: Arc<ProxyConfig>,
    client: Arc<reqwest::Client>,
) {
    use hyper::server::conn::http1;
    use hyper::service::service_fn;
    use hyper_util::rt::TokioIo;

    let io = TokioIo::new(stream);
    let service = service_fn(move |req: hyper::Request<hyper::body::Incoming>| {
        let cfg = config.clone();
        let client = client.clone();
        async move { forward_request(req, cfg, client).await }
    });

    let _ = http1::Builder::new().serve_connection(io, service).await;
}

fn full_body(data: bytes::Bytes) -> BoxBody<bytes::Bytes, std::io::Error> {
    http_body_util::Full::new(data)
        .map_err(|e| match e {})
        .boxed()
}

async fn forward_request(
    req: hyper::Request<hyper::body::Incoming>,
    config: Arc<ProxyConfig>,
    client: Arc<reqwest::Client>,
) -> Result<hyper::Response<BoxBody<bytes::Bytes, std::io::Error>>, Infallible> {
    let method = req.method().clone();
    let uri = req.uri().clone();

    if method == hyper::Method::OPTIONS {
        return Ok(hyper::Response::builder()
            .status(200)
            .header("Access-Control-Allow-Origin", "*")
            .header("Access-Control-Allow-Methods", "GET, POST, PUT, DELETE, OPTIONS")
            .header("Access-Control-Allow-Headers", "*")
            .body(full_body(bytes::Bytes::new()))
            .unwrap());
    }

    let path_and_query = uri.path_and_query().map(|pq| pq.as_str()).unwrap_or("/");
    let target_url = format!(
        "{}{}",
        config.target_url.trim_end_matches('/'),
        path_and_query
    );

    let body_bytes = match req.into_body().collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(e) => {
            return Ok(hyper::Response::builder()
                .status(502)
                .body(full_body(bytes::Bytes::from(format!("Read error: {}", e))))
                .unwrap());
        }
    };

    let req_method =
        reqwest::Method::from_bytes(method.as_str().as_bytes()).unwrap_or(reqwest::Method::POST);

    let response = match client
        .request(req_method, &target_url)
        .header("Authorization", format!("Bearer {}", config.bearer_token))
        .header("Content-Type", "application/json")
        .header("User-Agent", "Antigravity-Client/1.0")
        .body(body_bytes.to_vec())
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return Ok(hyper::Response::builder()
                .status(502)
                .body(full_body(bytes::Bytes::from(format!("Upstream error: {}", e))))
                .unwrap());
        }
    };

    let mut builder = hyper::Response::builder()
        .status(response.status().as_u16())
        .header("Access-Control-Allow-Origin", "*");

    for (name, value) in response.headers() {
        let lower = name.as_str().to_lowercase();
        if lower == "transfer-encoding" || lower == "connection" || lower == "content-length" {
            continue;
        }
        if let (Ok(hn), Ok(hv)) = (
            hyper::header::HeaderName::from_bytes(name.as_str().as_bytes()),
            hyper::header::HeaderValue::from_bytes(value.as_bytes()),
        ) {
            builder = builder.header(hn, hv);
        }
    }

    let stream = response
        .bytes_stream()
        .map_ok(Frame::data)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e));
    let body = StreamBody::new(stream).boxed();

    Ok(builder
        .body(body)
        .unwrap_or_else(|_| hyper::Response::new(full_body(bytes::Bytes::from("Proxy error")))))
}
