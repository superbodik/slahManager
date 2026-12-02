use std::collections::HashMap;

use slah_core::log;
use slah_core::winupdate::{InstallOutcome, UpdateItem, UpdateKind};
use windows::Win32::Foundation::{DECIMAL, VARIANT_BOOL};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::UpdateAgent::{
    IUpdate, IUpdateCollection, IUpdateSession, IWindowsDriverUpdate, UpdateCollection, UpdateSession,
    orcSucceeded, orcSucceededWithErrors, ssWindowsUpdate,
};
use windows::core::{BSTR, Interface, Result};

const APPLICATION: &str = "slahManager";
const SECURITY_CATEGORY: &str = "0fa1201d-4330-4fa8-8ae9-b877473b6441";
const DRIVER_EPOCH_OFFSET: i64 = 25_569;
const SECONDS_PER_DAY: i64 = 86_400;

pub struct Agent {
    session: IUpdateSession,
    found: HashMap<String, IUpdate>,
}

impl Agent {
    pub fn create() -> Result<Self> {
        let session: IUpdateSession = unsafe { CoCreateInstance(&UpdateSession, None, CLSCTX_INPROC_SERVER)? };
        unsafe { session.SetClientApplicationID(&BSTR::from(APPLICATION))? };
        Ok(Self { session, found: HashMap::new() })
    }

    pub fn search(&mut self, kind: UpdateKind) -> Result<Vec<UpdateItem>> {
        let criteria = match kind {
            UpdateKind::Drivers => "IsInstalled=0 and Type='Driver' and IsHidden=0",
            UpdateKind::Software => "IsInstalled=0 and Type='Software' and IsHidden=0",
        };

        let updates = unsafe {
            let searcher = self.session.CreateUpdateSearcher()?;
            searcher.SetOnline(VARIANT_BOOL::from(true))?;
            if kind == UpdateKind::Drivers {
                searcher.SetServerSelection(ssWindowsUpdate)?;
            }
            searcher.Search(&BSTR::from(criteria))?.Updates()?
        };

        let mut items = Vec::new();
        for index in 0..unsafe { updates.Count()? } {
            let update = unsafe { updates.get_Item(index)? };
            let item = describe(&update, kind)?;
            self.found.insert(item.id.clone(), update);
            items.push(item);
        }

        log::info(&format!("Windows Update search: {} found", items.len()));
        Ok(items)
    }

    pub fn install(&mut self, ids: &[String], stage: &dyn Fn(bool)) -> Result<InstallOutcome> {
        let collection: IUpdateCollection = unsafe { CoCreateInstance(&UpdateCollection, None, CLSCTX_INPROC_SERVER)? };
        let mut chosen = Vec::new();

        for id in ids {
            let Some(update) = self.found.get(id) else {
                continue;
            };
            unsafe {
                if !update.EulaAccepted()?.as_bool() {
                    update.AcceptEula()?;
                }
                collection.Add(update)?;
            }
            chosen.push(id.clone());
        }

        let mut outcome = InstallOutcome::default();
        if chosen.is_empty() {
            return Ok(outcome);
        }

        stage(false);
        unsafe {
            let downloader = self.session.CreateUpdateDownloader()?;
            downloader.SetUpdates(&collection)?;
            downloader.Download()?;
        }

        stage(true);
        let result = unsafe {
            let installer = self.session.CreateUpdateInstaller()?;
            installer.SetUpdates(&collection)?;
            installer.Install()?
        };

        for (index, id) in chosen.iter().enumerate() {
            let code = unsafe { result.GetUpdateResult(index as i32)?.ResultCode()? };
            if code == orcSucceeded || code == orcSucceededWithErrors {
                outcome.installed.push(id.clone());
                self.found.remove(id);
            } else {
                outcome.failed += 1;
                log::error(&format!("Windows Update could not install {id}, result {}", code.0));
            }
        }
        outcome.reboot_required = unsafe { result.RebootRequired()?.as_bool() };
        log::info(&format!("Windows Update installed {}, failed {}", outcome.installed.len(), outcome.failed));
        Ok(outcome)
    }
}

fn describe(update: &IUpdate, kind: UpdateKind) -> Result<UpdateItem> {
    unsafe {
        let id = update.Identity()?.UpdateID()?.to_string();
        let title = update.Title()?.to_string();
        let size_bytes = update.MaxDownloadSize().map(decimal_to_u64).unwrap_or(0);
        let mut category = String::new();
        let mut version = String::new();
        let mut security = false;

        if kind == UpdateKind::Drivers {
            if let Ok(driver) = update.cast::<IWindowsDriverUpdate>() {
                category = driver.DriverClass().map(|value| value.to_string()).unwrap_or_default();
                version = driver.DriverVerDate().map(date_text).unwrap_or_default();
            }
        } else if let Ok(categories) = update.Categories() {
            for index in 0..categories.Count()? {
                let entry = categories.get_Item(index)?;
                if entry.CategoryID()?.to_string().eq_ignore_ascii_case(SECURITY_CATEGORY) {
                    security = true;
                }
                if category.is_empty() {
                    category = entry.Name()?.to_string();
                }
            }
        }

        Ok(UpdateItem { id, title, category, version, size_bytes, security })
    }
}

fn decimal_to_u64(value: DECIMAL) -> u64 {
    unsafe {
        let low = value.Anonymous2.Lo64;
        let scale = value.Anonymous1.Anonymous.scale;
        low / 10u64.pow(u32::from(scale).min(18))
    }
}

fn date_text(days_since_1899: f64) -> String {
    let seconds = (days_since_1899 as i64 - DRIVER_EPOCH_OFFSET) * SECONDS_PER_DAY;
    if seconds <= 0 {
        return String::new();
    }
    slah_core::clock::iso_date(seconds)
}
