const KB: u64 = 1024;
const MB: u64 = KB * 1024;
const GB: u64 = MB * 1024;
const TB: u64 = GB * 1024;

pub fn percent(value: f32) -> String {
    format!("{value:.1} %").replace('.', ",")
}

fn scaled(bytes: u64, unit: u64) -> String {
    let tenths = (u128::from(bytes) * 10 + u128::from(unit / 2)) / u128::from(unit);
    format!("{},{}", tenths / 10, tenths % 10)
}

pub fn gigabytes(bytes: u64) -> String {
    scaled(bytes, GB)
}

pub fn memory(value: Option<u64>) -> String {
    value.map_or_else(|| "N/D".into(), bytes)
}

fn bytes(value: u64) -> String {
    let (unit, suffix) = match value {
        TB.. => (TB, "TB"),
        GB.. => (GB, "GB"),
        MB.. => (MB, "MB"),
        KB.. => (KB, "KB"),
        _ => return format!("{value} B"),
    };
    format!("{} {suffix}", scaled(value, unit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_memory_is_distinct_from_zero_bytes() {
        assert_eq!(memory(None), "N/D");
        assert_eq!(memory(Some(0)), "0 B");
        assert_eq!(memory(Some(1536)), "1,5 KB");
        assert_eq!(memory(Some(u64::MAX)), bytes(u64::MAX));
    }

    #[test]
    fn rounds_to_one_decimal() {
        assert_eq!(percent(12.34), "12,3 %");
        assert_eq!(percent(12.36), "12,4 %");
        assert_eq!(percent(0.0), "0,0 %");
        assert_eq!(gigabytes(GB + GB / 2), "1,5");
        assert_eq!(bytes(1590), "1,6 KB");
    }

    #[test]
    fn binary_boundaries_and_extremes() {
        for (value, label) in [
            (0, "0 B"),
            (1023, "1023 B"),
            (KB, "1,0 KB"),
            (MB - 1, "1024,0 KB"),
            (MB, "1,0 MB"),
            (GB, "1,0 GB"),
            (GB + GB / 2, "1,5 GB"),
            (TB, "1,0 TB"),
            (u64::MAX, "16777216,0 TB"),
        ] {
            assert_eq!(bytes(value), label);
        }
    }
}
