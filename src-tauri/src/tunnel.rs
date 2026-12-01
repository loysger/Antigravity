//! Connection lifecycle placeholder for the public client template.

use tokio::sync::watch;

/// Starts a lightweight background heartbeat placeholder until shutdown is signaled.
pub fn start_connection_monitor(
    _gateway_url: String,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        let _ = shutdown_rx.changed().await;
    });
}
