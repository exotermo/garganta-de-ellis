//! Live web page of the spacetime view, served alongside the window with the standard
//! library only: `GET /` (page with the latest state), `/state.json` and `/events`
//! (Server-Sent Events). Read-only; it never sends commands to the simulation.
use std::{
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

#[derive(Default)]
struct Latest {
    version: u64,
    json: String,
}
type Shared = Arc<(Mutex<Latest>, Condvar)>;

pub struct SpacetimeWeb {
    shared: Shared,
    pub address: SocketAddr,
}

impl SpacetimeWeb {
    /// Bind and serve in background threads; one thread per connected page.
    pub fn start(address: &str) -> std::io::Result<Self> {
        let listener = TcpListener::bind(address)?;
        let address = listener.local_addr()?;
        let shared: Shared = Arc::default();
        let accept = shared.clone();
        thread::Builder::new()
            .name("spacetime-web".into())
            .spawn(move || {
                for stream in listener.incoming().flatten() {
                    let shared = accept.clone();
                    let _ = thread::Builder::new()
                        .name("spacetime-client".into())
                        .spawn(move || {
                            let _ = serve(stream, &shared);
                        });
                }
            })?;
        Ok(Self { shared, address })
    }
    /// Replace the state every page shows and wake the event streams.
    pub fn publish(&self, json: String) {
        let (lock, wake) = &*self.shared;
        let mut latest = lock.lock().unwrap_or_else(|e| e.into_inner());
        latest.version += 1;
        latest.json = json;
        wake.notify_all();
    }
}

fn serve(stream: TcpStream, shared: &Shared) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    // Drain the headers; the request body is never used.
    let mut header = String::new();
    for _ in 0..100 {
        header.clear();
        if reader.read_line(&mut header)? == 0 || header == "\r\n" || header == "\n" {
            break;
        }
    }
    let mut parts = request.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let path = path.split('?').next().unwrap_or("");
    let mut out = stream;
    if method != "GET" {
        return respond(
            &mut out,
            "405 Method Not Allowed",
            "text/plain",
            b"GET only",
        );
    }
    let (lock, wake) = &**shared;
    let snapshot = || {
        let latest = lock.lock().unwrap_or_else(|e| e.into_inner());
        (latest.version, latest.json.clone())
    };
    match path {
        "/" | "/index.html" => {
            let (version, json) = snapshot();
            let page = portal_render::spacetime_page::page((version > 0).then_some(json.as_str()));
            respond(
                &mut out,
                "200 OK",
                "text/html; charset=utf-8",
                page.as_bytes(),
            )
        }
        "/state.json" => {
            let (_, json) = snapshot();
            respond(&mut out, "200 OK", "application/json", json.as_bytes())
        }
        "/events" => {
            out.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\nretry: 1000\n\n",
            )?;
            let mut seen = 0;
            loop {
                let (version, json) = {
                    let latest = lock.lock().unwrap_or_else(|e| e.into_inner());
                    let (latest, _) = wake
                        .wait_timeout_while(latest, Duration::from_secs(10), |l| l.version == seen)
                        .unwrap_or_else(|e| e.into_inner());
                    (latest.version, latest.json.clone())
                };
                if version == seen {
                    // Keep-alive comment; a closed page ends the loop with a write error.
                    out.write_all(b": idle\n\n")?;
                } else {
                    seen = version;
                    out.write_all(format!("data: {json}\n\n").as_bytes())?;
                }
                out.flush()?;
            }
        }
        _ => respond(&mut out, "404 Not Found", "text/plain", b"not found"),
    }
}

fn respond(out: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        out,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    out.write_all(body)?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn get(address: SocketAddr, path: &str) -> String {
        let mut s = TcpStream::connect(address).unwrap();
        write!(s, "GET {path} HTTP/1.1\r\nHost: test\r\n\r\n").unwrap();
        let mut body = String::new();
        s.read_to_string(&mut body).unwrap();
        body
    }

    #[test]
    fn serves_page_state_and_live_events() {
        let web = SpacetimeWeb::start("127.0.0.1:0").unwrap();
        web.publish(r#"{"tick":1}"#.into());
        let page = get(web.address, "/");
        assert!(page.starts_with("HTTP/1.1 200 OK"));
        assert!(page.contains(r#"const INITIAL = {"tick":1};"#));
        assert!(get(web.address, "/state.json").ends_with(r#"{"tick":1}"#));
        assert!(get(web.address, "/nada").starts_with("HTTP/1.1 404"));

        let mut events = TcpStream::connect(web.address).unwrap();
        events
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(events, "GET /events HTTP/1.1\r\n\r\n").unwrap();
        let mut reader = BufReader::new(events);
        let mut line = String::new();
        let mut next_data = |reader: &mut BufReader<TcpStream>| loop {
            line.clear();
            reader.read_line(&mut line).unwrap();
            if let Some(data) = line.strip_prefix("data: ") {
                return data.trim_end().to_string();
            }
        };
        assert_eq!(next_data(&mut reader), r#"{"tick":1}"#);
        web.publish(r#"{"tick":2}"#.into());
        assert_eq!(next_data(&mut reader), r#"{"tick":2}"#);
    }
}
