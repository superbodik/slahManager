use slint::{Model, ModelRc, VecModel};

use crate::SetupOption;

pub fn update(current: ModelRc<SetupOption>, rows: Vec<SetupOption>) -> Option<ModelRc<SetupOption>> {
    if current.row_count() != rows.len() {
        return Some(ModelRc::new(VecModel::from(rows)));
    }

    for (index, row) in rows.into_iter().enumerate() {
        current.set_row_data(index, row);
    }
    None
}
