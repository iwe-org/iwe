use std::time::{Duration, UNIX_EPOCH};

use chrono::{DateTime, Local};
use diwe::config::{Configuration, Format, TemplateDates};

fn fixed_time() -> std::time::SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_700_000_000)
}

fn formatted(format: &str) -> String {
    let now: DateTime<Local> = fixed_time().into();
    now.format(format).to_string()
}

#[test]
fn stock_config_formats_keys_and_content() {
    let mut config = Configuration::template();
    config.workspace.locale = Some("en_US".to_string());
    config.markdown.locale = Some("en_US".to_string());

    assert_eq!(
        config.template_dates(fixed_time()),
        TemplateDates {
            key_today: formatted("%Y-%m-%d"),
            key_now: formatted("%Y-%m-%d"),
            content_today: formatted("%b %d, %Y"),
            content_now: formatted("%b %d, %Y"),
        }
    );
}

#[test]
fn time_formats_override_now() {
    let mut config = Configuration::template();
    config.workspace.date_format = Some("%Y/%m".to_string());
    config.workspace.time_format = Some("%H".to_string());
    config.markdown.date_format = Some("%d".to_string());
    config.markdown.time_format = Some("%M".to_string());

    assert_eq!(
        config.template_dates(fixed_time()),
        TemplateDates {
            key_today: formatted("%Y/%m"),
            key_now: formatted("%H"),
            content_today: formatted("%d"),
            content_now: formatted("%M"),
        }
    );
}

#[test]
fn djot_content_uses_djot_formats() {
    let mut config = Configuration::template();
    config.format = Format::Djot;
    config.markdown.date_format = Some("%d".to_string());
    config.djot.date_format = Some("%m".to_string());
    config.djot.time_format = Some("%Y".to_string());

    let dates = config.template_dates(fixed_time());

    assert_eq!(
        (dates.content_today, dates.content_now),
        (formatted("%m"), formatted("%Y"))
    );
}
