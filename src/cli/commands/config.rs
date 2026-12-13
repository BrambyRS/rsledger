use crate::config;
use std::io::Write;

/// Updates config fields from the provided arguments and saves to disk.
pub fn run_config(
    config_folder: Option<String>,
    config_journal: Option<String>,
    config_parse_journal: Option<String>,
    config_stock_prices_journal: Option<String>,
    config_exchange_rates_journal: Option<String>,
    config: &mut config::Config,
) -> crate::Result<()> {
    return config::edit_config(
        config_folder,
        config_journal,
        config_parse_journal,
        config_stock_prices_journal,
        config_exchange_rates_journal,
        config,
    );
}

pub fn display_config(config: &config::Config, writer: &mut impl Write) -> crate::Result<()> {
    let contents = toml::to_string(config).map_err(|e| {
        crate::error::RsledgerError::ParseError(
            "config".to_string(),
            format!("failed to serialize configuration: {e}"),
        )
    })?;

    writeln!(writer, "Config path: {}", config::Config::path().display())?;
    write!(writer, "{contents}")?;
    return Ok(());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn empty_config() -> config::Config {
        config::Config {
            default_journal_folder: "".to_string(),
            default_journal: "".to_string(),
            default_parse_journal: "".to_string(),
            default_stock_prices_journal: "".to_string(),
            default_exchange_rates_journal: "".to_string(),
        }
    }

    #[test]
    fn returns_error_when_no_options_provided() {
        let mut cfg = empty_config();
        let result = run_config(None, None, None, None, None, &mut cfg);
        assert!(result.is_err());
    }

    #[test]
    fn sets_folder_when_provided() {
        let mut cfg = empty_config();
        assert!(
            run_config(
                Some("/tmp/journals".to_string()),
                None,
                None,
                None,
                None,
                &mut cfg,
            )
            .is_ok()
        );
        assert_eq!(cfg.default_journal_folder, "/tmp/journals");
    }

    #[test]
    fn changing_main_journal_preserves_other_journals() {
        let mut cfg = config::Config {
            default_journal_folder: "/journals".to_string(),
            default_journal: "old.journal".to_string(),
            default_parse_journal: "history.journal".to_string(),
            default_stock_prices_journal: "custom_prices.journal".to_string(),
            default_exchange_rates_journal: "custom_rates.journal".to_string(),
        };

        let result = run_config(
            None,
            Some("new.journal".to_string()),
            None,
            None,
            None,
            &mut cfg,
        );

        assert!(result.is_ok());
        assert_eq!(cfg.default_journal, "new.journal");
        assert_eq!(cfg.default_parse_journal, "history.journal");
        assert_eq!(cfg.default_stock_prices_journal, "custom_prices.journal");
        assert_eq!(cfg.default_exchange_rates_journal, "custom_rates.journal");
    }

    #[test]
    fn displays_path_and_contents() {
        let cfg = config::Config {
            default_journal_folder: "/journals".to_string(),
            default_journal: "main.journal".to_string(),
            default_parse_journal: "all.journal".to_string(),
            default_stock_prices_journal: "prices.journal".to_string(),
            default_exchange_rates_journal: "rates.journal".to_string(),
        };
        let mut output = Cursor::new(Vec::new());

        display_config(&cfg, &mut output).unwrap();

        let output = String::from_utf8(output.into_inner()).unwrap();
        assert!(output.starts_with("Config path: "));
        assert!(output.contains("default_journal = \"main.journal\""));
        assert!(output.contains("default_parse_journal = \"all.journal\""));
        assert!(output.contains("default_stock_prices_journal = \"prices.journal\""));
        assert!(output.contains("default_exchange_rates_journal = \"rates.journal\""));
    }
}
