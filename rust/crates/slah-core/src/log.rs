use std::fs::{self, OpenOptions};
use std::io::Write;
use std::sync::Mutex;

use crate::{clock, paths};

static GATE: Mutex<()> = Mutex::new(());

pub fn info(message: &str) {
    write("INFO", message);
}

pub fn error(message: &str) {
    write("ERROR", message);
}

fn write(level: &str, message: &str) {
    let Ok(_guard) = GATE.lock() else {
        return;
    };
    let folder = paths::logs_folder();
    if fs::create_dir_all(&folder).is_err() {
        return;
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(folder.join("app.log")) {
        let _ = writeln!(file, "{} [{level}] {message}", clock::utc_iso());
    }
}
