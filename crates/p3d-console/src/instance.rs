//! One window per user: a second launch asks the first to come forward.
use interprocess::local_socket::{prelude::*, GenericNamespaced, ListenerOptions, Stream};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::{
    io::{self, Read},
    path::Path,
    thread,
};

/// Keyed by the settings folder, so users and test runs don't reach each other.
fn socket_name(dir: &Path) -> String {
    let mut hasher = DefaultHasher::new();
    dir.hash(&mut hasher);
    format!("pulse3d-control-{:016x}.sock", hasher.finish())
}

pub fn listen(dir: &Path, on_show: impl Fn() + Send + 'static) -> io::Result<()> {
    let name = socket_name(dir);
    let listener = ListenerOptions::new()
        .name(name.to_ns_name::<GenericNamespaced>()?)
        .create_sync()?;
    thread::spawn(move || {
        // The connection is the whole message.
        for connection in listener.incoming() {
            if connection.is_ok() {
                on_show();
            }
        }
    });
    Ok(())
}

/// False when nothing is listening, for example if the headless daemon holds the lock.
pub fn ask_to_show(dir: &Path) -> bool {
    let Ok(mut connection) = socket_name(dir)
        .to_ns_name::<GenericNamespaced>()
        .and_then(Stream::connect)
    else {
        return false;
    };
    // Wait for the listener to hang up: Windows loses a caller that leaves before being accepted.
    let _ = connection.read(&mut [0]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn a_second_launch_reaches_the_first_only() {
        let base = std::env::temp_dir().join(format!("p3d-instance-{}", std::process::id()));
        let (mine, other) = (base.join("a"), base.join("b"));
        assert!(!ask_to_show(&mine), "nothing listening yet");
        let (tx, rx) = mpsc::channel();
        listen(&mine, move || tx.send(()).unwrap()).unwrap();
        assert!(!ask_to_show(&other));
        assert!(ask_to_show(&mine));
        rx.recv_timeout(Duration::from_secs(2)).unwrap();
    }
}
