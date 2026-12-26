use std::{env, io::{Read, Write}, os::unix::net::UnixStream, time::Instant};

fn main() -> std::io::Result<()> {
    let quiet = env::args().any(|a| a == "-q");
    let sock = env::args().nth(1).unwrap_or_else(|| "/tmp/invoice.sock".into());
    let start = Instant::now();
    let mut s = UnixStream::connect(sock)?;
    s.write_all(b"HEAD / HTTP/1.1\r\nHost: local\r\nConnection: close\r\n\r\n")?;
    let mut buf = [0u8; 128];
    let _ = s.read(&mut buf)?;
    if !quiet { println!("{}", "#".repeat((start.elapsed().as_millis() as usize).clamp(1, 40))); }
    Ok(())
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
