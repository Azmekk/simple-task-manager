use std::collections::HashMap;

/// How much one process uses one part of the GPU, such as 3D or video decoding.
#[derive(Clone, Debug)]
pub struct EngineUsage {
    pub process_id: u32,
    pub engine: String,
    pub percent: f64,
}

#[derive(Clone, Debug, Default)]
pub struct GraphicsUsage(Vec<EngineUsage>);

impl GraphicsUsage {
    pub fn new(engine_usages: Vec<EngineUsage>) -> Self {
        Self(engine_usages)
    }

    pub fn system_percent(&self) -> f64 {
        busiest_engine_percent(self.0.iter())
    }

    pub fn percent_of(&self, process_ids: &[u32]) -> f64 {
        busiest_engine_percent(
            self.0
                .iter()
                .filter(|usage| process_ids.contains(&usage.process_id)),
        )
    }
}

/// Adds up each engine across processes and returns the busiest, as Task Manager does.
fn busiest_engine_percent<'usage>(usages: impl Iterator<Item = &'usage EngineUsage>) -> f64 {
    let mut percent_by_engine: HashMap<&str, f64> = HashMap::new();
    for usage in usages {
        *percent_by_engine.entry(&usage.engine).or_default() += usage.percent;
    }
    percent_by_engine
        .into_values()
        .fold(0.0, f64::max)
        .min(100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(process_id: u32, engine: &str, percent: f64) -> EngineUsage {
        EngineUsage {
            process_id,
            engine: engine.to_owned(),
            percent,
        }
    }

    fn graphics() -> GraphicsUsage {
        GraphicsUsage::new(vec![
            usage(1, "3D", 30.0),
            usage(2, "3D", 25.0),
            usage(1, "Copy", 40.0),
        ])
    }

    #[test]
    fn reports_the_busiest_engine_across_processes() {
        assert!((graphics().system_percent() - 55.0).abs() < f64::EPSILON);
    }

    #[test]
    fn counts_only_the_processes_of_an_app() {
        assert!((graphics().percent_of(&[1]) - 40.0).abs() < f64::EPSILON);
        assert!((graphics().percent_of(&[1, 2]) - 55.0).abs() < f64::EPSILON);
        assert!(graphics().percent_of(&[3]).abs() < f64::EPSILON);
    }
}
