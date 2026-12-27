mod tracker_comms;
mod tracker_comms_http;
mod tracker_comms_udp;

pub use tracker_comms::*;
pub use tracker_comms_udp::UdpTrackerClient;

// Tributary: librqbit sends only TCP through its SOCKS5 proxy. A UDP tracker asked directly gets
// the address the proxy is there to hide, so a proxied session turns them off.
static UDP_TRACKERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Whether torrents ask their `udp://` trackers, from their next start on (for all sessions).
pub fn allow_udp_trackers(allow: bool) {
    UDP_TRACKERS.store(allow, std::sync::atomic::Ordering::SeqCst);
}

pub fn udp_trackers_allowed() -> bool {
    UDP_TRACKERS.load(std::sync::atomic::Ordering::SeqCst)
}
