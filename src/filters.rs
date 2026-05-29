#[askama::filter_fn]
pub fn human_datetime(dt: &time::OffsetDateTime, _: &dyn askama::Values) -> askama::Result<String> {
    let format = time::macros::format_description!("[day]/[month]/[year] [hour]:[minute]:[second]");
    dt.format(&format)
        .map_err(|e| askama::Error::Custom(Box::new(e)))
}

#[askama::filter_fn]
pub fn format_money(val: &f64, _: &dyn askama::Values) -> askama::Result<String> {
    if *val < 0.0 {
        Ok(format!("-${:.2}", -val))
    } else {
        Ok(format!("${:.2}", val))
    }
}

#[askama::filter_fn]
pub fn format_qty(val: &f64, _: &dyn askama::Values) -> askama::Result<String> {
    let s = format!("{:.4}", val);
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    Ok(trimmed.to_string())
}
