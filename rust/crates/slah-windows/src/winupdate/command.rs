use std::sync::mpsc::Sender;

use slah_core::winupdate::{InstallOutcome, UpdateFailure, UpdateItem, UpdateKind};

pub enum Command {
    Search {
        kind: UpdateKind,
        reply: Sender<Result<Vec<UpdateItem>, UpdateFailure>>,
    },
    Install {
        ids: Vec<String>,
        stage: Box<dyn Fn(bool) + Send>,
        reply: Sender<Result<InstallOutcome, UpdateFailure>>,
    },
}
