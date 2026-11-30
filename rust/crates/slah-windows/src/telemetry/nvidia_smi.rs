use std::path::PathBuf;

use crate::process;

pub struct GpuReading {
    pub temperature: Option<i32>,
    pub load: Option<i32>,
    pub power_watts: Option<f64>,
}

pub fn read() -> Option<GpuReading> {
    let tool = tool_path()?;
    let output = process::run(
        tool.to_str()?,
        &["--query-gpu=temperature.gpu,utilization.gpu,power.draw", "--format=csv,noheader,nounits"],
    )
    .ok()?;

    if output.code != 0 {
        return None;
    }

    let line = output.stdout.lines().next()?;
    let fields: Vec<f64> = line.split(',').map(|field| field.trim().parse::<f64>().unwrap_or(f64::NAN)).collect();
    if fields.len() < 3 {
        return None;
    }

    let value = |index: usize| fields.get(index).copied().filter(|number| number.is_finite());
    Some(GpuReading {
        temperature: value(0).map(|number| number.round() as i32),
        load: value(1).map(|number| number.round() as i32),
        power_watts: value(2),
    })
}

fn tool_path() -> Option<PathBuf> {
    let system = std::env::var_os("SystemRoot").map(PathBuf::from)?.join("System32").join("nvidia-smi.exe");
    system.exists().then_some(system)
}
