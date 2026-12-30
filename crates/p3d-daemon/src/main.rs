//! Headless front end: one JSON request per line on stdin, replies and events on stdout.
use p3d_daemon::{data_dir, ipc, Service};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = Service::start(data_dir(), |event| ipc::send(&event.to_json()))?;
    for line in std::io::stdin().lines() {
        match ipc::parse(&line?) {
            Ok(r) => ipc::send(&ipc::response(r.id, service.dispatch(&r.method, &r.params))),
            Err(e) => ipc::send(&serde_json::json!({ "error": e })),
        }
    }
    service.shutdown();
    Ok(())
}
