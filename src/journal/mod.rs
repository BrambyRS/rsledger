pub(crate) mod account;
pub(crate) mod commodity_value;
pub(crate) mod price;
pub(crate) mod transaction;
mod utils; // Private module for support functions and types

use std::hash::Hash;
use std::hash::Hasher;
use std::io::Write;

const MAX_INCLUDE_DEPTH: usize = 10; // Maximum depth for included files to prevent infinite recursion

/// A journal file handler that can read and write content of/to a journal file.
pub struct JournalFile {
    /// The path to the journal file.
    path: std::path::PathBuf,
}

impl JournalFile {
    /// Creates a new `JournalFile` instance with the given path.
    ///
    pub fn new(path: std::path::PathBuf) -> Self {
        Self { path }
    }

    /// Creates a new, empty, journal file at the specified path if one does not already exist.
    ///
    /// # Examples
    /// ```
    /// let mut journal_file = journalist::JournalFile::new("path/to/journal.journal");
    /// let result = journal_file.create();
    /// ```
    pub fn create(&self) -> crate::Result<()> {
        // Create the journal file if it doesn't exist
        if !self.path.exists() {
            if let Some(parent) = self.path.parent() {
                match std::fs::create_dir_all(parent) {
                    Ok(_) => (),
                    Err(e) => {
                        return Err(crate::error::RsledgerError::PathIoError {
                            operation: "create journal directory",
                            path: parent.to_path_buf(),
                            source: e,
                        });
                    }
                }
            }

            match std::fs::File::create(&self.path) {
                Ok(_) => return Ok(()),
                Err(e) => {
                    return Err(crate::error::RsledgerError::PathIoError {
                        operation: "create journal file",
                        path: self.path.clone(),
                        source: e,
                    });
                }
            }
        }

        return Err(crate::error::RsledgerError::PathIoError {
            operation: "create journal file",
            path: self.path.clone(),
            source: std::io::Error::new(std::io::ErrorKind::AlreadyExists, "file already exists"),
        });
    }

    /// Reads the journal file in full and return a `Journal` struct containing the data.
    ///
    /// # Examples
    /// ```
    /// let mut journal_file = journalist::JournalFile::new("path/to/journal.journal");
    /// let journal = match journal_file.load() {
    ///     Ok(j) => j,
    ///     Err(e) => {
    ///         eprintln!("Error loading journal: {}", e);
    ///         return;
    ///     }
    /// };
    /// ```
    pub fn load(&mut self) -> crate::Result<Journal> {
        match read_journal_file(&self.path, 0) {
            Ok((transactions, prices)) => return Ok(Journal::new(transactions, prices)),
            Err(e) => return Err(e),
        };
    }

    /// Adds an entry to the journal file.
    ///
    /// The entry can be any type that implements the `Display` trait, such as a transaction or a price directive.
    ///
    /// # Examples
    /// ```
    /// let mut journal_file = journalist::JournalFile::new("path/to/journal.journal");
    /// let transaction = types::transaction::Transaction::new(...);
    /// let result = journal_file.add_entry(&transaction);
    /// ```
    pub fn add_entry(&mut self, entry: &dyn std::fmt::Display) -> crate::Result<()> {
        // Open the file in append mode
        let mut file: std::fs::File =
            match std::fs::OpenOptions::new().append(true).open(&self.path) {
                Ok(f) => f,
                Err(e) => {
                    return Err(crate::error::RsledgerError::PathIoError {
                        operation: "open journal for writing",
                        path: self.path.clone(),
                        source: e,
                    });
                }
            };

        // Write the entry to file using its implemented Display trait
        match writeln!(file, "{entry}") {
            Ok(_) => return Ok(()),
            Err(e) => {
                return Err(crate::error::RsledgerError::PathIoError {
                    operation: "write journal entry",
                    path: self.path.clone(),
                    source: e,
                });
            }
        };
    }

    /// Appends a transaction to the journal file, followed by a blank line.
    ///
    /// The blank line is required by the hledger journal format to separate
    /// multi-line transaction entries from one another.
    pub fn append_transaction(
        &mut self,
        transaction: &transaction::Transaction,
    ) -> crate::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&self.path)
            .map_err(|source| crate::error::RsledgerError::PathIoError {
                operation: "open journal for writing",
                path: self.path.clone(),
                source,
            })?;
        // Transaction's Display does not include a trailing newline on the last posting,
        // so writeln! supplies one; the extra \n in the format string adds the blank
        // line separator that the journal parser requires between entries.
        writeln!(file, "{transaction}\n").map_err(|source| {
            crate::error::RsledgerError::PathIoError {
                operation: "write journal transaction",
                path: self.path.clone(),
                source,
            }
        })?;
        Ok(())
    }

    /// Getter for path field of JournalFile struct.
    pub fn path(&self) -> &std::path::PathBuf {
        &self.path
    }
}

/// An in-memory representation of a journal.
///
/// Contains the transactions and prices that have been read from a journal file,
/// or generated by the application.
pub struct Journal {
    /// All transactions in the journal along with their hash values.
    pub transactions: Vec<(u64, transaction::Transaction)>,
    /// All price directives in the journal along with their hash values.
    pub prices: Vec<(u64, price::PriceDirective)>,
}

impl Journal {
    /// Creates a new journal with the given path. Counts the number of each type of directive
    /// in the journal but does not read the contents of the journal into memory.
    ///
    /// # Examples
    /// ```
    /// let journal = journalist::Journal::new("path/to/journal.journal");
    /// ```
    pub fn new(
        transactions: Vec<(u64, transaction::Transaction)>,
        prices: Vec<(u64, price::PriceDirective)>,
    ) -> Self {
        Self {
            transactions,
            prices,
        }
    }
}

/// Reads a journal file and returns a tuple containing a vector of transactions and a vector of price directives.
/// the `include_depth` parameter is used to track the depth of inclued files to prevent infinite recursion.
/// If the include depth exceeds 10, an error is returned.
///
/// # Examples
/// ```
/// let (transactions, prices) = read_journal_file(&std::path::PathBuf, 0);
/// ```
fn read_journal_file(
    journal_file: &std::path::PathBuf,
    include_depth: usize,
) -> crate::Result<(
    Vec<(u64, transaction::Transaction)>,
    Vec<(u64, price::PriceDirective)>,
)> {
    // Initialise empty vectors for transactions and prices
    let mut transactions: Vec<(u64, transaction::Transaction)> = Vec::new();
    let mut prices: Vec<(u64, price::PriceDirective)> = Vec::new();

    // Read the lines of the journal file
    let file_content: String = match std::fs::read_to_string(journal_file) {
        Ok(content) => content,
        Err(e) => {
            return Err(crate::error::RsledgerError::PathIoError {
                operation: "read journal",
                path: journal_file.clone(),
                source: e,
            });
        }
    };
    let mut lines = file_content.lines();

    // This is not a foor loop because we need to be able to advance the iterator
    // multiple times to parse elements that span multiple lines, such as transactions.
    loop {
        // Advance iterator to the next line or break if there are no more lines
        let line: &str = match lines.next() {
            Some(l) => l,
            None => break,
        };

        let directive_type: utils::DirectiveType = utils::identify_directive_type(line);

        match directive_type {
            utils::DirectiveType::Include => {
                // Check if we're already at the maximum depth
                // TODO: Really, this should be a circular include check
                if include_depth >= MAX_INCLUDE_DEPTH {
                    return Err(crate::error::RsledgerError::IncludeDepthExceeded(
                        journal_file.clone(),
                    ));
                }

                // Get the path and check whether the included file exists either relative to the current journal file
                // or as an absolute path. If it doesn't exist, return an error.
                let mut included_file_path: std::path::PathBuf = match utils::parse_include(line) {
                    Ok(path) => path,
                    Err(e) => return Err(e),
                };

                // First check for a relative path
                let parent_dir: std::path::PathBuf = match journal_file.parent() {
                    Some(parent) => parent.to_path_buf(),
                    None => std::path::PathBuf::new(),
                };
                let relative_path: std::path::PathBuf = parent_dir.join(&included_file_path);
                if relative_path.exists() {
                    included_file_path = relative_path;
                } else {
                    // If the relative path doesn't exist, check for an absolute path
                    if !included_file_path.exists() {
                        return Err(crate::error::RsledgerError::PathIoError {
                            operation: "find included journal",
                            path: included_file_path,
                            source: std::io::Error::new(
                                std::io::ErrorKind::NotFound,
                                "file does not exist",
                            ),
                        });
                    }
                }

                let (included_transactions, included_prices) =
                    read_journal_file(&included_file_path, include_depth + 1)?;

                transactions.extend(included_transactions);
                prices.extend(included_prices);
            }

            utils::DirectiveType::Transaction => {
                // Handle transaction directive
                // Get the date from this line
                let (date, description): (chrono::NaiveDate, String) =
                    match utils::parse_transaction_header(line) {
                        Ok((d, desc)) => (d, desc),
                        Err(e) => return Err(e),
                    };

                // Keep advancing through the lines until we reach a blank line, which indicates the end of the transaction.
                let mut postings: Vec<transaction::posting::Posting> = Vec::new();
                loop {
                    let posting_line: &str = match lines.next() {
                        Some(l) => l,
                        None => break,
                    };

                    // If the line is empty, we've reached the end of the transaction
                    if posting_line.trim().is_empty() {
                        break;
                    }

                    // Strip any comment and pass the posting line into the from_str implementation of the Posting struct
                    let stripped_posting_line: &str = utils::trim_comments(posting_line);
                    let posting: transaction::posting::Posting =
                        match transaction::posting::Posting::from_str(stripped_posting_line) {
                            Ok(p) => p,
                            Err(e) => return Err(e),
                        };

                    postings.push(posting);
                }

                let transaction: transaction::Transaction =
                    transaction::Transaction::new(date, description, postings);
                let mut hasher = std::hash::DefaultHasher::new();
                transaction.hash(&mut hasher);
                let transaction_hash: u64 = hasher.finish();

                transactions.push((transaction_hash, transaction));
            }
            utils::DirectiveType::Price => {
                // We can simply strip the line and send it to use the from_str implementation
                let stripped_line: &str = utils::trim_comments(line);
                let price: price::PriceDirective =
                    match price::PriceDirective::from_str(stripped_line) {
                        Ok(p) => p,
                        Err(e) => return Err(e),
                    };
                let mut hasher = std::hash::DefaultHasher::new();
                price.hash(&mut hasher);
                let price_hash: u64 = hasher.finish();
                prices.push((price_hash, price));
            }
            utils::DirectiveType::None => {
                // Ignore lines that are not recognized as directives
            }
        }
    }

    return Ok((transactions, prices));
}
