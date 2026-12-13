pub mod add;
pub mod config;
pub mod import;
pub mod import_prices;
pub mod new;
pub mod price;

use crate::cli::args::{Args, Command};
use crate::config as app_config;
use crate::journal;

use std::io::{BufRead, Write};

enum DefaultJournalType {
    Transactions,
    ExchangeRates,
    Prices,
}

fn get_parse_journal_file(
    path_arg: &str,
    config: &app_config::Config,
) -> crate::Result<journal::JournalFile> {
    if !path_arg.is_empty() {
        return Ok(journal::JournalFile::new(std::path::PathBuf::from(
            path_arg,
        )));
    }

    if config.default_journal_folder.is_empty() {
        return Err(crate::error::RsledgerError::CliError(
            "No journal path provided and default journal folder not set in config.".to_string(),
        ));
    }

    let parse_journal_name = if config.default_parse_journal.is_empty() {
        &config.default_journal
    } else {
        &config.default_parse_journal
    };

    if parse_journal_name.is_empty() {
        return Err(crate::error::RsledgerError::CliError(
            "No parse journal path provided and no default parse/default journal set in config."
                .to_string(),
        ));
    }

    return Ok(journal::JournalFile::new(
        std::path::Path::new(&config.default_journal_folder).join(parse_journal_name),
    ));
}

fn get_journal_file(
    path_arg: &str,
    config: &app_config::Config,
    journal_type: DefaultJournalType,
) -> crate::Result<journal::JournalFile> {
    if !path_arg.is_empty() {
        return Ok(journal::JournalFile::new(std::path::PathBuf::from(
            path_arg,
        )));
    }
    match journal_type {
        DefaultJournalType::Transactions => {
            if config.default_journal_folder.is_empty() || config.default_journal.is_empty() {
                return Err(crate::error::RsledgerError::CliError(
                    "No journal path provided and default journal not set in config.".to_string(),
                ));
            }
            return Ok(journal::JournalFile::new(
                std::path::Path::new(&config.default_journal_folder).join(&config.default_journal),
            ));
        }
        DefaultJournalType::ExchangeRates => {
            if config.default_journal_folder.is_empty()
                || config.default_exchange_rates_journal.is_empty()
            {
                return Err(crate::error::RsledgerError::CliError(
                    "No journal path provided and default exchange rates journal not set in config."
                        .to_string(),
                ));
            }
            return Ok(journal::JournalFile::new(
                std::path::Path::new(&config.default_journal_folder)
                    .join(&config.default_exchange_rates_journal),
            ));
        }
        DefaultJournalType::Prices => {
            if config.default_journal_folder.is_empty()
                || config.default_stock_prices_journal.is_empty()
            {
                return Err(crate::error::RsledgerError::CliError(
                    "No journal path provided and default stock prices journal not set in config."
                        .to_string(),
                ));
            }
            return Ok(journal::JournalFile::new(
                std::path::Path::new(&config.default_journal_folder)
                    .join(&config.default_stock_prices_journal),
            ));
        }
    }
}

/// Routes the parsed CLI arguments to the appropriate command handler.
/// Returns `Err` on any failure so that `main` can print the error and exit.
pub fn dispatch(
    args: Args,
    mut config: app_config::Config,
    reader: &mut impl BufRead,
    writer: &mut impl Write,
) -> crate::Result<()> {
    match args.command {
        Command::New { open } => {
            let jf = match get_journal_file(
                &args.journal_path,
                &config,
                DefaultJournalType::Transactions,
            ) {
                Ok(jf) => jf,
                Err(e) => return Err(e),
            };
            return new::run_new(jf, open, reader, writer);
        }
        Command::Add => {
            let jf = match get_journal_file(
                &args.journal_path,
                &config,
                DefaultJournalType::Transactions,
            ) {
                Ok(jf) => jf,
                Err(e) => return Err(e),
            };
            return add::run_add(jf, reader, writer);
        }
        Command::Price {
            exchange_rate,
            price,
        } => {
            if exchange_rate && price {
                return Err(crate::error::RsledgerError::CliError(
                    "Cannot be both exchange rate and price at the same time.".to_string(),
                ));
            }
            let journal_type = if exchange_rate {
                DefaultJournalType::ExchangeRates
            } else if price {
                DefaultJournalType::Prices
            } else {
                DefaultJournalType::Transactions
            };
            let jf = match get_journal_file(&args.journal_path, &config, journal_type) {
                Ok(jf) => jf,
                Err(e) => return Err(e),
            };
            return crate::cli::commands::price::run_price(jf, reader, writer);
        }
        Command::Import {
            csv_file,
            parser,
            rule_sheet,
            accept_partial_matches,
        } => {
            let write_journal_file = match get_journal_file(
                &args.journal_path,
                &config,
                DefaultJournalType::Transactions,
            ) {
                Ok(jf) => jf,
                Err(e) => return Err(e),
            };
            let parse_journal_file = match get_parse_journal_file(&args.journal_path, &config) {
                Ok(jf) => jf,
                Err(e) => return Err(e),
            };
            return import::run_import(
                write_journal_file,
                parse_journal_file,
                &std::path::PathBuf::from(&csv_file),
                parser,
                &rule_sheet,
                accept_partial_matches,
                reader,
                writer,
            );
        }
        Command::ImportPrices { csv_file } => {
            let write_journal_file =
                match get_journal_file(&args.journal_path, &config, DefaultJournalType::Prices) {
                    Ok(jf) => jf,
                    Err(e) => return Err(e),
                };
            let parse_journal_file = match get_parse_journal_file(&args.journal_path, &config) {
                Ok(jf) => jf,
                Err(e) => return Err(e),
            };
            return import_prices::run_import_prices(
                write_journal_file,
                parse_journal_file,
                &std::path::PathBuf::from(&csv_file),
            );
        }
        Command::Config {
            view,
            config_folder,
            config_journal,
            config_parse_journal,
            config_stock_prices_journal,
            config_exchange_rates_journal,
        } => {
            let changes_requested = config_folder.is_some()
                || config_journal.is_some()
                || config_parse_journal.is_some()
                || config_stock_prices_journal.is_some()
                || config_exchange_rates_journal.is_some();

            if changes_requested {
                config::run_config(
                    config_folder,
                    config_journal,
                    config_parse_journal,
                    config_stock_prices_journal,
                    config_exchange_rates_journal,
                    &mut config,
                )?;
                config.save();
            } else if !view {
                return Err(crate::error::RsledgerError::CliError(
                    "Provide at least one config option or use --view.".to_string(),
                ));
            }

            return config::display_config(&config, writer);
        }
    }
}
