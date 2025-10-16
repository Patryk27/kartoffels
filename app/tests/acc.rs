#![feature(async_fn_track_caller)]

mod acc {
    mod challenges;
    mod index;
    mod tutorial;
}

use anyhow::Result;
use avt::Vt;
use base64::Engine;
use flate2::read::GzDecoder;
use futures_util::{Sink, SinkExt, Stream, StreamExt};
use kartoffels_auth::{Session, SessionId};
use kartoffels_server::System;
use kartoffels_utils::Asserter;
use kartoffels_worlds::World;
use std::io::{Cursor, Read};
use std::net::SocketAddr;
use std::path::Path;
use std::time::Duration;
use termwiz::input::{
    KeyCode, KeyCodeEncodeModes, KeyboardEncoding, Modifiers,
};
use tokio::net::TcpListener;
use tokio::task::{self, JoinHandle};
use tokio::time;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_util::sync::CancellationToken;
use tracing_subscriber::filter::LevelFilter;
use tungstenite::Error as WsError;

type Stdin = Box<dyn Sink<WsMessage, Error = WsError> + Unpin>;
type Stdout = Box<dyn Stream<Item = Result<WsMessage, WsError>> + Unpin>;

struct TestContext {
    system: System,
    addr: SocketAddr,
    server: JoinHandle<Result<()>>,
    term: Vt,
    stdin: Stdin,
    stdout: Stdout,
}

impl TestContext {
    pub const INDEX: &str =
        "welcome to kartoffels, a game where you're given a potato";

    pub async fn new() -> Self {
        let mut this = Self::new_ex(80, 30).await;

        this.wait_for(Self::INDEX).await;
        this
    }

    async fn new_ex(cols: usize, rows: usize) -> Self {
        _ = tracing_subscriber::fmt()
            .with_max_level(LevelFilter::DEBUG)
            .with_test_writer()
            .try_init();

        let system = System::new(None).await.unwrap();
        let shutdown = CancellationToken::new();

        let (addr, server, stdin, stdout) =
            Self::start(cols, rows, system.clone(), shutdown).await;

        Self {
            system,
            addr,
            server,
            term: Vt::new(cols, rows),
            stdin,
            stdout,
        }
    }

    async fn start(
        cols: usize,
        rows: usize,
        system: System,
        shutdown: CancellationToken,
    ) -> (SocketAddr, JoinHandle<Result<()>>, Stdin, Stdout) {
        let socket = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let addr = socket.local_addr().unwrap();

        let server = task::spawn(kartoffels_server::http::start(
            socket, system, shutdown,
        ));

        let client = time::timeout(Duration::from_secs(1), async move {
            loop {
                time::sleep(Duration::from_millis(1)).await;

                let conn =
                    tokio_tungstenite::connect_async(format!("ws://{addr}"))
                        .await;

                if let Ok((client, _)) = conn {
                    break client;
                }
            }
        })
        .await
        .unwrap();

        let (mut stdin, mut stdout) = client.split();

        stdin
            .send(WsMessage::Text(
                format!("{{ \"cols\": {cols}, \"rows\": {rows} }}").into(),
            ))
            .await
            .unwrap();

        stdout.next().await.unwrap().unwrap();

        (addr, server, Box::new(stdin), Box::new(stdout))
    }

    fn assert(&self, expected: impl AsRef<Path>, actual: impl AsRef<str>) {
        let expected = expected.as_ref();

        let expected_dir = Path::new("tests")
            .join("acc")
            .join(expected.parent().unwrap());

        let expected_file = expected.file_name().unwrap();

        Asserter::new(expected_dir).assert(expected_file, actual);
    }

    pub async fn recv(&mut self) {
        let compressed_stdout =
            self.stdout.next().await.unwrap().unwrap().into_data();

        let mut stdout = Vec::new();

        GzDecoder::new(Cursor::new(compressed_stdout))
            .read_to_end(&mut stdout)
            .unwrap();

        self.term.feed_str(&String::from_utf8_lossy(&stdout));
    }

    pub async fn press(&mut self, key: KeyCode) {
        self.press_ex(key, Modifiers::NONE).await;
    }

    pub async fn press_ex(&mut self, key: KeyCode, mods: Modifiers) {
        let payload: Vec<_> = {
            let modes = KeyCodeEncodeModes {
                encoding: KeyboardEncoding::Xterm,
                application_cursor_keys: false,
                newline_mode: false,
                modify_other_keys: None,
            };

            let is_down = true;

            key.encode(mods, modes, is_down).unwrap().into()
        };

        self.stdin
            .send(WsMessage::Binary(payload.into()))
            .await
            .unwrap();
    }

    #[track_caller]
    pub async fn sync(&mut self, version: u64) {
        self.wait_for(&format!("v{version}")).await;
    }

    #[track_caller]
    pub async fn wait_for(&mut self, text: &str) {
        let result = time::timeout(Duration::from_secs(1), async {
            while !self.stdout().contains(text) {
                self.recv().await;
            }
        })
        .await;

        if result.is_err() {
            panic!(
                "wait_for(\"{text}\") failed, stdout was:\n\n{}",
                self.stdout()
            );
        }
    }

    #[track_caller]
    pub async fn wait_for_window(&mut self, title: &str) {
        self.wait_for(&format!("─ {title} ─")).await;
    }

    #[track_caller]
    pub async fn wait_while(&mut self, text: &str) {
        let result = time::timeout(Duration::from_secs(1), async {
            while self.stdout().contains(text) {
                self.recv().await;
            }
        })
        .await;

        if result.is_err() {
            panic!(
                "wait_while(\"{text}\") failed, stdout was:\n\n{}",
                self.stdout()
            );
        }
    }

    #[track_caller]
    pub async fn wait_while_modal(&mut self, title: &str) {
        self.wait_while(&format!("─ {title} ─")).await;
    }

    #[track_caller]
    pub fn see(&mut self, text: &str) {
        let stdout = self.stdout();

        if !stdout.contains(text) {
            panic!("see(\"{text}\") failed, stdout was:\n\n{stdout}");
        }
    }

    #[track_caller]
    pub fn see_frame(&mut self, expected: impl AsRef<Path>) {
        self.assert(expected, self.stdout());
    }

    #[track_caller]
    pub fn dont_see(&mut self, text: &str) {
        let stdout = self.stdout();

        if stdout.contains(text) {
            panic!("dont_see(\"{text}\") failed, stdout was:\n\n{stdout}");
        }
    }

    pub async fn upload_bot(&mut self, payload: &[u8]) {
        let src = base64::engine::general_purpose::STANDARD.encode(payload);

        let bracketed_paste_beg = "\x1b[200~";
        let bracketed_paste_end = "\x1b[201~";

        let payload = bracketed_paste_beg
            .bytes()
            .chain(src.bytes())
            .chain(bracketed_paste_end.bytes())
            .collect();

        self.press(KeyCode::Char('u')).await;
        self.stdin.send(WsMessage::Binary(payload)).await.unwrap();
    }

    pub async fn upload_bot_http(&mut self, session: SessionId, src: &[u8]) {
        let url = format!("http://{}/sessions/{session}/bots", self.addr);

        reqwest::Client::new()
            .post(url)
            .body(src.to_owned())
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
    }

    pub async fn world(&self) -> World {
        self.system.worlds.list().await.into_iter().next().unwrap()
    }

    pub async fn session(&self) -> Session {
        self.system
            .auth
            .sessions(None)
            .await
            .into_iter()
            .next()
            .unwrap()
    }

    pub fn stdout(&self) -> String {
        self.term.text().join("\n")
    }
}

impl Drop for TestContext {
    fn drop(&mut self) {
        self.server.abort();
    }
}
