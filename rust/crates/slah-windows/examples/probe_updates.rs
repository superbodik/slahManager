use slah_core::winupdate::UpdateKind;
use slah_windows::winupdate::WindowsUpdateWorker;

fn main() {
    let worker = WindowsUpdateWorker::start();
    for kind in [UpdateKind::Drivers, UpdateKind::Software] {
        match worker.search(kind) {
            Ok(items) => {
                println!("{kind:?}: {}", items.len());
                for item in items {
                    println!("  {} | {} | {} | {} bytes | security {}", item.title, item.category, item.version, item.size_bytes, item.security);
                }
            }
            Err(failure) => println!("{kind:?}: failed {failure:?}"),
        }
    }
}
