//! Messages for the system journal, so that they can be read however the
//! daemon was started: `journalctl -t motifsaverd`.

use std::io::IsTerminal;
use std::os::unix::net::UnixDatagram;

const SOCKET: &str = "/run/systemd/journal/socket";

/// One entry; the journal's own format allows no line breaks in a value.
fn entry(text: &str) -> String {
    let text = text.replace('\n', " ");
    format!("SYSLOG_IDENTIFIER=motifsaverd\nPRIORITY=6\nMESSAGE={text}\n")
}

/// Sends a line to the journal, and to the terminal if there is one.
pub fn log(text: &str) {
    let sent = UnixDatagram::unbound()
        .and_then(|socket| socket.send_to(entry(text).as_bytes(), SOCKET))
        .is_ok();
    if !sent || std::io::stderr().is_terminal() {
        eprintln!("{text}");
    }
}
