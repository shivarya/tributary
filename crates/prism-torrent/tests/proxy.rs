//! Torrents behind a SOCKS5 proxy: nothing goes around it. (On its own: the switch for UDP
//! trackers is one for the whole process.)

use prism_torrent::{TorrentEngine, TorrentSource};
use std::time::Duration;
use tokio::net::{TcpListener, UdpSocket};
use tokio::time::timeout;

#[tokio::test]
async fn only_the_proxy_is_called() {
    let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tracker = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let dir = tempfile::tempdir().unwrap();
    let engine = TorrentEngine::start(
        &dir.path().join("state"),
        dir.path().join("out"),
        &|_: &str| true,
        Some(format!("socks5://{}", proxy.local_addr().unwrap())),
        0,
    )
    .await
    .unwrap();
    assert_eq!(
        engine.listen_addr(),
        None,
        "peers could call past the proxy"
    );

    let magnet = TorrentSource::Url(format!(
        "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567\
         &tr=udp%3A%2F%2F127.0.0.1%3A{}%2Fannounce&tr=http%3A%2F%2F127.0.0.1%3A9%2Fannounce",
        tracker.local_addr().unwrap().port()
    ));
    let mut packet = [0u8; 256];
    tokio::select! {
        _ = engine.inspect(&magnet) => {}
        heard = async {
            // The HTTP tracker is asked, through the proxy; the UDP one never is.
            timeout(Duration::from_secs(10), proxy.accept())
                .await
                .expect("the proxy isn't used")
                .unwrap();
            timeout(Duration::from_secs(3), tracker.recv_from(&mut packet)).await
        } => assert!(heard.is_err(), "a UDP tracker was asked past the proxy"),
    }
    engine.shutdown().await;
}

/// The proxy looks up the trackers' names: asked here, the user's DNS server and internet provider
/// would learn which trackers they use.
#[tokio::test]
async fn the_proxy_looks_up_tracker_names() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dir = tempfile::tempdir().unwrap();
    let engine = TorrentEngine::start(
        &dir.path().join("state"),
        dir.path().join("out"),
        &|_: &str| true,
        Some(format!("socks5://{}", proxy.local_addr().unwrap())),
        0,
    )
    .await
    .unwrap();
    // A name that exists nowhere: only a proxy that is given the name can be asked for it.
    let magnet = TorrentSource::Url(
        "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567\
         &tr=http%3A%2F%2Ftracker.invalid%2Fannounce"
            .into(),
    );
    let asked = async {
        let (mut call, _) = proxy.accept().await.unwrap();
        // The greeting (version, number of methods, methods), answered with "no password".
        let mut head = [0u8; 2];
        call.read_exact(&mut head).await.unwrap();
        let mut methods = vec![0u8; head[1].into()];
        call.read_exact(&mut methods).await.unwrap();
        call.write_all(&[5, 0]).await.unwrap();
        // The request: version, connect, reserved, address type (3 = a name), its length, the name.
        let mut request = [0u8; 5];
        call.read_exact(&mut request).await.unwrap();
        assert_eq!(request[3], 3, "the name was looked up outside the proxy");
        let mut name = vec![0u8; request[4].into()];
        call.read_exact(&mut name).await.unwrap();
        String::from_utf8(name).unwrap()
    };
    tokio::select! {
        _ = engine.inspect(&magnet) => panic!("the magnet can't be resolved"),
        name = timeout(Duration::from_secs(10), asked) => {
            assert_eq!(name.expect("the proxy was never asked for the tracker"), "tracker.invalid");
        }
    }
    engine.shutdown().await;
}
