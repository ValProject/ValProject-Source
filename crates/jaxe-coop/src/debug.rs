      use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub const DEFAULT_PORT: u16 = 7791;
 const ANSWER_WITHIN: Duration = Duration::from_secs(10);

type Asked = (String, Sender<String>);

pub struct Debug {
    asked: Mutex<VecDeque<Asked>>,
    pub addr: SocketAddr,
         stopping: AtomicBool,
         threads: Mutex<Vec<JoinHandle<()>>>,
    clients: Mutex<Vec<(TcpStream, JoinHandle<()>)>>,
}

 pub fn port(value: Option<&str>) -> Option<u16> {
    match value.map(str::trim) {
        None | Some("" | "0" | "off") => None,
        Some("1" | "on") => Some(DEFAULT_PORT),
        Some(other) => other.parse().ok().filter(|&p| p != 0),
    }
}

impl Debug {
         pub fn start(port: u16) -> std::io::Result<Arc<Self>> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
        let debug = Arc::new(Self {
            asked: Mutex::new(VecDeque::new()),
            addr: listener.local_addr()?,
            stopping: AtomicBool::new(false),
            threads: Mutex::new(Vec::new()),
            clients: Mutex::new(Vec::new()),
        });
        let shared = debug.clone();
        let listening = std::thread::Builder::new().name("jaxe-coop-debug".into()).spawn(move || {
            for stream in listener.incoming().flatten() {
                if shared.stopping.load(Ordering::Acquire) {
                    return;
                }
                let Ok(kept) = stream.try_clone() else { continue };
                let client = shared.clone();
                if let Ok(thread) = std::thread::Builder::new().name("jaxe-coop-debug-client".into()).spawn(move || client.serve(stream)) {
                    let mut clients = shared.clients.lock().unwrap_or_else(|e| e.into_inner());
                    clients.retain(|(_, t)| !t.is_finished());
                    clients.push((kept, thread));
                }
            }
        })?;
        debug.threads.lock().unwrap_or_else(|e| e.into_inner()).push(listening);
        Ok(debug)
    }

              pub fn stop(&self) {
        self.stopping.store(true, Ordering::Release);
        let _ = TcpStream::connect_timeout(&self.addr, Duration::from_millis(500));
        for thread in std::mem::take(&mut *self.threads.lock().unwrap_or_else(|e| e.into_inner())) {
            let _ = thread.join();
        }
        self.asked.lock().unwrap_or_else(|e| e.into_inner()).clear();
        for (stream, thread) in std::mem::take(&mut *self.clients.lock().unwrap_or_else(|e| e.into_inner())) {
            let _ = stream.shutdown(std::net::Shutdown::Both);
            let _ = thread.join();
        }
    }

    fn serve(&self, stream: TcpStream) {
        let Ok(mut writer) = stream.try_clone() else { return };
        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else { return };
            let line = line.trim().to_owned();
            if line.is_empty() {
                continue;
            }
            let (tx, rx) = channel();
            self.asked.lock().unwrap_or_else(|e| e.into_inner()).push_back((line, tx));
            let answer = rx.recv_timeout(ANSWER_WITHIN).unwrap_or_else(|_| "no answer: the game's tick is not running".to_owned());
            if writeln!(writer, "{}", answer.replace('\n', " | ")).is_err() {
                return;
            }
        }
    }

         pub fn next(&self) -> Option<Asked> {
        self.asked.lock().unwrap_or_else(|e| e.into_inner()).pop_front()
    }
}

 pub fn ask(port: u16, line: &str) -> std::io::Result<String> {
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
    stream.set_read_timeout(Some(ANSWER_WITHIN + Duration::from_secs(2)))?;
    writeln!(stream, "{line}")?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer)?;
    Ok(answer.trim_end().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_reads_as_a_port() {
        assert_eq!(port(None), None);
        assert_eq!(port(Some("off")), None);
        assert_eq!(port(Some("1")), Some(DEFAULT_PORT));
        assert_eq!(port(Some("7800")), Some(7800));
        assert_eq!(port(Some("no")), None);
    }

    #[test]
    fn a_stopped_port_frees_its_threads_and_its_port() {
        for _ in 0..3 {
            let debug = Debug::start(0).unwrap();
            let port = debug.addr.port();
            let idle = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            std::thread::sleep(Duration::from_millis(50));
            debug.stop();
            drop(idle);
            let again = Debug::start(port).unwrap();
            again.stop();
        }
    }

    #[test]
    fn a_line_is_answered_by_whoever_takes_it() {
        let debug = Debug::start(0).unwrap();
        assert!(debug.addr.ip().is_loopback());
        let port = debug.addr.port();
        let taker = {
            let debug = debug.clone();
            std::thread::spawn(move || {
                loop {
                    if let Some((line, answer)) = debug.next() {
                        let _ = answer.send(format!("you said {line}\nsecond line"));
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(2));
                }
            })
        };
        assert_eq!(ask(port, "  hello there ").unwrap(), "you said hello there | second line");
        taker.join().unwrap();
    }
}
