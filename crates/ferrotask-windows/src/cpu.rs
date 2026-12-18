pub(crate) fn normalize_cpu_percent(raw: f32, logical_cores: usize) -> f32 {
    if logical_cores == 0 || !raw.is_finite() {
        return 0.0;
    }

    #[expect(clippy::cast_precision_loss)]
    let cores = logical_cores as f32;
    (raw / cores).clamp(0.0, 100.0)
}

#[cfg(test)]
mod tests {
    use super::normalize_cpu_percent;

    #[test]
    fn divides_usage_by_logical_cores() {
        assert!((normalize_cpu_percent(75.0, 2) - 37.5).abs() < f32::EPSILON);
    }

    #[test]
    fn six_busy_cores_out_of_twelve_use_half_the_cpu() {
        assert!((normalize_cpu_percent(600.0, 12) - 50.0).abs() < f32::EPSILON);
    }

    #[test]
    fn caps_excess_usage_at_one_hundred() {
        assert!((normalize_cpu_percent(450.0, 4) - 100.0).abs() < f32::EPSILON);
    }

    #[test]
    fn returns_zero_without_cores() {
        assert!(normalize_cpu_percent(100.0, 0).abs() < f32::EPSILON);
    }

    #[test]
    fn clamps_negative_usage_to_zero() {
        assert!(normalize_cpu_percent(-20.0, 2).abs() < f32::EPSILON);
    }

    #[test]
    fn returns_zero_for_non_finite_usage() {
        for raw in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(normalize_cpu_percent(raw, 2).abs() < f32::EPSILON);
        }
    }
}
