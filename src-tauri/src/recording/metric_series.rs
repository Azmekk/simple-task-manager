use serde::{Deserialize, Serialize};

const CHART_POINT_LIMIT: usize = 300;

/// One value per second.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct MetricSeries(Vec<f32>);

#[derive(Clone, Debug, Serialize)]
pub struct MetricReport {
    pub average: f64,
    pub peak: f64,
    pub points: Vec<f32>,
}

impl MetricSeries {
    pub fn add(&mut self, value: f64) {
        self.0.push(value as f32);
    }

    pub fn peak(&self) -> f64 {
        f64::from(self.0.iter().copied().fold(0.0, f32::max))
    }

    pub fn report(&self) -> MetricReport {
        MetricReport {
            average: self.average(),
            peak: self.peak(),
            points: self.chart_points(),
        }
    }

    /// Empty when the values were never measured.
    pub fn report_if_recorded(&self) -> Option<MetricReport> {
        (!self.0.is_empty()).then(|| self.report())
    }

    fn average(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let total: f64 = self.0.iter().copied().map(f64::from).sum();
        total / self.0.len() as f64
    }

    /// Shortens long recordings by keeping the highest value of each stretch, so peaks stay visible.
    fn chart_points(&self) -> Vec<f32> {
        let values_per_point = self.0.len().div_ceil(CHART_POINT_LIMIT).max(1);
        self.0
            .chunks(values_per_point)
            .map(|values| values.iter().copied().fold(0.0, f32::max))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_average_and_peak() {
        let series = MetricSeries(vec![10.0, 20.0, 60.0]);
        let report = series.report();

        assert!((report.average - 30.0).abs() < f64::EPSILON);
        assert!((report.peak - 60.0).abs() < f64::EPSILON);
        assert_eq!(report.points, vec![10.0, 20.0, 60.0]);
    }

    #[test]
    fn keeps_a_short_peak_in_a_long_recording() {
        let mut values = vec![5.0; 10_000];
        values[4_321] = 99.0;
        let points = MetricSeries(values).report().points;

        assert!(points.len() <= CHART_POINT_LIMIT);
        assert!(points.contains(&99.0));
    }
}
