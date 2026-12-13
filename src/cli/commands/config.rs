use crate::config;

/// Updates config fields from the provided arguments and saves to disk.
pub fn run_config(
    config_folder: Option<String>,
    config_journal: Option<String>,
    config_stock_prices_journal: Option<String>,
    config_exchange_rates_journal: Option<String>,
    config: &mut config::Config,
) -> crate::Result<()> {
    config::edit_config(
        config_folder,
        config_journal,
        config_stock_prices_journal,
        config_exchange_rates_journal,
        config,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_config() -> config::Config {
        config::Config {
            default_journal_folder: "".to_string(),
            default_journal: "".to_string(),
            default_stock_prices_journal: "".to_string(),
            default_exchange_rates_journal: "".to_string(),
        }
    }

    #[test]
    fn returns_error_when_no_options_provided() {
        let mut cfg = empty_config();
        let result = run_config(None, None, None, None, &mut cfg);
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
            default_stock_prices_journal: "custom_prices.journal".to_string(),
            default_exchange_rates_journal: "custom_rates.journal".to_string(),
        };

        let result = run_config(None, Some("new.journal".to_string()), None, None, &mut cfg);

        assert!(result.is_ok());
        assert_eq!(cfg.default_journal, "new.journal");
        assert_eq!(cfg.default_stock_prices_journal, "custom_prices.journal");
        assert_eq!(cfg.default_exchange_rates_journal, "custom_rates.journal");
    }
}
