use clap::{Parser, Subcommand, ValueEnum};

#[derive(ValueEnum, Clone)]
pub enum ParserOptions {
    Avanza,
    HSBCDebit,
    HSBCCredit,
    SebDebit,
    SebSavings,
    Volksbank,
}

#[derive(Subcommand)]
pub enum Command {
    New {
        #[arg(
            long = "open",
            help = "When creating a new journal, also add an opening transaction with the current date."
        )]
        open: bool,
    },
    Add,
    Price {
        #[arg(
            short = 'e',
            long = "exchange-rate",
            help = "Add the entry to the default exchange rates journal file."
        )]
        exchange_rate: bool,

        #[arg(
            short = 'p',
            long = "price",
            help = "Add the entry to the default prices journal file."
        )]
        price: bool,
    },
    Import {
        #[arg(help = "CSV file to import from.")]
        csv_file: String,

        #[arg(help = "Parser logic to use when importing the CSV file.")]
        parser: ParserOptions,

        #[arg(
            long = "rule-sheet",
            help = "Path to a .toml file containing classification rules to apply when importing the transactions. If not provided, no classification rules will be applied.",
            default_value = ""
        )]
        rule_sheet: String,

        #[arg(
            short = 'y',
            long = "yes",
            help = "Automatically accept all partial matches as duplicates without prompting."
        )]
        accept_partial_matches: bool,
    },
    ImportPrices {
        #[arg(help = "Positions CSV file to import prices from.")]
        csv_file: String,
    },
    Config {
        #[arg(
            short = 'v',
            long = "view",
            help = "Display the config path and current configuration."
        )]
        view: bool,

        #[arg(
            short = 'f',
            long = "folder",
            help = "Journal folder to set as default."
        )]
        config_folder: Option<String>,

        #[arg(
            short = 'j',
            long = "journal",
            help = "File name of journal file in default folder to use."
        )]
        config_journal: Option<String>,

        #[arg(
            long = "parse-journal",
            help = "File name of journal file in default folder to parse for existing entries during import deduplication."
        )]
        config_parse_journal: Option<String>,

        #[arg(
            short = 's',
            long = "stock-prices-journal",
            help = "File name of journal file in default folder to use for stock prices."
        )]
        config_stock_prices_journal: Option<String>,

        #[arg(
            short = 'e',
            long = "exchange-rates-journal",
            help = "File name of journal file in default folder to use for exchange rates."
        )]
        config_exchange_rates_journal: Option<String>,
    },
}

#[derive(Parser)]
#[command(version, about = "Plain text CLI accounting tool inspired by hledger.", long_about = None)]
pub struct Args {
    #[command(subcommand, help = "Entry point to execute.")]
    pub command: Command,

    #[arg(
        short = 'p',
        long = "path",
        default_value = "",
        help = "Path to the journal file to use."
    )]
    pub journal_path: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_only_marks_explicit_options_as_present() {
        let args = Args::try_parse_from(["rsledger", "config", "-j", "new.journal"]).unwrap();

        match args.command {
            Command::Config {
                view,
                config_folder,
                config_journal,
                config_parse_journal,
                config_stock_prices_journal,
                config_exchange_rates_journal,
            } => {
                assert!(!view);
                assert_eq!(config_folder, None);
                assert_eq!(config_journal, Some("new.journal".to_string()));
                assert_eq!(config_parse_journal, None);
                assert_eq!(config_stock_prices_journal, None);
                assert_eq!(config_exchange_rates_journal, None);
            }
            _ => panic!("expected config command"),
        }
    }

    #[test]
    fn config_accepts_parse_journal_option() {
        let args = Args::try_parse_from(["rsledger", "config", "--parse-journal", "main.journal"])
            .unwrap();

        match args.command {
            Command::Config {
                config_parse_journal,
                ..
            } => {
                assert_eq!(config_parse_journal, Some("main.journal".to_string()));
            }
            _ => panic!("expected config command"),
        }
    }
}
