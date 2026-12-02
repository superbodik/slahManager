use std::sync::mpsc::{Sender, channel};

use slah_core::log;
use slah_core::winupdate::{InstallOutcome, UpdateFailure, UpdateItem, UpdateKind};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

use super::agent::Agent;
use super::command::Command;

#[derive(Clone)]
pub struct WindowsUpdateWorker {
    sender: Sender<Command>,
}

impl WindowsUpdateWorker {
    pub fn start() -> Self {
        let (sender, receiver) = channel::<Command>();

        std::thread::spawn(move || {
            let initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            let mut agent: Option<Agent> = None;

            for command in receiver {
                if agent.is_none() {
                    agent = Agent::create().map_err(|error| log::error(&format!("Windows Update is not available: {error}"))).ok();
                }
                match command {
                    Command::Search { kind, reply } => {
                        let result = match agent.as_mut() {
                            Some(agent) => agent.search(kind).map_err(classify),
                            None => Err(UpdateFailure::Other),
                        };
                        let _ = reply.send(result);
                    }
                    Command::Install { ids, stage, reply } => {
                        let result = match agent.as_mut() {
                            Some(agent) => agent.install(&ids, stage.as_ref()).map_err(classify),
                            None => Err(UpdateFailure::Other),
                        };
                        let _ = reply.send(result);
                    }
                }
            }

            drop(agent);
            if initialized {
                unsafe { CoUninitialize() };
            }
        });

        Self { sender }
    }

    pub fn search(&self, kind: UpdateKind) -> Result<Vec<UpdateItem>, UpdateFailure> {
        let (reply, answer) = channel();
        self.sender.send(Command::Search { kind, reply }).map_err(|_| UpdateFailure::Other)?;
        answer.recv().map_err(|_| UpdateFailure::Other)?
    }

    pub fn install(&self, ids: Vec<String>, stage: impl Fn(bool) + Send + 'static) -> Result<InstallOutcome, UpdateFailure> {
        let (reply, answer) = channel();
        self.sender.send(Command::Install { ids, stage: Box::new(stage), reply }).map_err(|_| UpdateFailure::Other)?;
        answer.recv().map_err(|_| UpdateFailure::Other)?
    }
}

fn classify(error: windows::core::Error) -> UpdateFailure {
    log::error(&format!("Windows Update failed: {error}"));
    UpdateFailure::from_code(error.code().0 as u32)
}
