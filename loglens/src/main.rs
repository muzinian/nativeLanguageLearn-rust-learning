mod cli;
mod config;
mod matcher;
mod model;
mod parser;
#[cfg(test)]
mod records;
mod timestamp;

use crate::cli::{CliAction::Help, CliAction::Run, CliOptions};
use crate::config::{ConfigError, resolve_ignore_case};
use crate::matcher::{AndFilter, Filter, KeywordFilter, LogLevelFilter, TimeRangeFilter};
use crate::model::{LogLevel, LogRecord};
use crate::parser::{LogParseError, parse_log_line};

use std::fs::File;
use std::io::{BufRead, BufReader, Write};

#[derive(Debug)]
enum AppError {
    Usage {
        message: String,
    },
    ReadFile {
        path: String,
        source: std::io::Error,
    },
    ParseLine {
        line_number: usize,
        content: String,
        source: LogParseError,
    },
    WriteOutput {
        source: std::io::Error,
    },
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Usage { message } => write!(f, "{message}"),
            AppError::ReadFile { path, source } => write!(f, "read file {path} failed: {source}"),
            AppError::ParseLine {
                line_number,
                content,
                source,
            } => write!(
                f,
                "parse line {line_number} failed: {content}; reason: {source:?}"
            ),
            AppError::WriteOutput { source } => {
                write!(f, "cannot write to output;reason: {source:?}")
            }
        }
    }
}

fn main() {
    match run() {
        Ok(()) => {}
        Err(err) => {
            let exit_code = match err {
                AppError::ReadFile { .. } => 1,
                AppError::Usage { .. } => 2,
                AppError::ParseLine { .. } => 3,
                AppError::WriteOutput { .. } => 4,
            };
            eprintln!("{err}");
            std::process::exit(exit_code);
        }
    }
}

fn run() -> Result<(), AppError> {
    let mut args = std::env::args();
    //跳过程序名字
    let _programs = args.next();

    let cli_action = CliOptions::parse(args).map_err(|e| AppError::Usage { message: e.message })?;
    match cli_action {
        Help => {
            print_help();
            Ok(())
        }
        Run(value) => {
            let mut file_ignore_case = None;
            if let Some(config_path) = value.config_path {
                match config::load_file_ignore_case(&config_path) {
                    Ok(value) => {
                        file_ignore_case = Some(value);
                    }
                    Err(source) => match source {
                        ConfigError::InvalidContent { content } => {
                            return Err(AppError::Usage { message: content });
                        }
                        ConfigError::ConfigFileReadError { path, error } => {
                            return Err(AppError::ReadFile {
                                path,
                                source: error,
                            });
                        }
                    },
                }
            }
            let ignore_case = resolve_ignore_case(false, file_ignore_case, value.ignore_case);
            let keyword_filter = KeywordFilter::new(value.keyword, ignore_case);
            let time_range_filter =
                match value.time_range {
                    None => None,
                    Some((begin, end)) => Some(TimeRangeFilter::new(begin, end).ok_or_else(
                        || AppError::Usage {
                            message: "begin must be less than or equal to end".to_string(),
                        },
                    )?),
                };
            let log_level_filter = value.level.map(LogLevelFilter::new);
            match (time_range_filter, log_level_filter) {
                (None, None) => scan_log(&value.path, &keyword_filter),
                (Some(time_range_filter), None) => {
                    let and_filter = AndFilter::new(keyword_filter, time_range_filter);
                    scan_log(&value.path, &and_filter)
                }
                (None, Some(log_level_filter)) => {
                    let and_filter = AndFilter::new(keyword_filter, log_level_filter);
                    scan_log(&value.path, &and_filter)
                }
                (Some(time_range_filter), Some(log_level_filter)) => {
                    let and_filter = AndFilter::new(keyword_filter, log_level_filter);
                    let all_filter = AndFilter::new(and_filter, time_range_filter);
                    scan_log(&value.path, &all_filter)
                }
            }
        }
    }
}

fn print_help() {
    let help_message = "Usage: loglens <LOG_FILE> <KEYWORD> [--config <CONFIG_FILE>] [--ignore-case] [--level <LOG_LEVEL>] [--begin <UNIX_SECONDS>] [--end <UNIX_SECONDS>]\n\nLog format: LEVEL message/unix_seconds LEVEL message/RFC3339 LEVEL message\nLEVEL: INFO, WARN, or ERROR\n\nExit codes: 1 read error, 2 usage error, 3 parse error, 4 write output error";
    println!("{help_message}");
}

fn scan_log(path: &str, filter: &impl Filter) -> Result<(), AppError> {
    let mut output = std::io::stdout();
    scan_log_with_limit(path, filter, None, &mut output)
}

fn scan_log_with_limit(
    path: &str,
    filter: &impl Filter,
    max_matches: Option<usize>,
    output: &mut impl Write,
) -> Result<(), AppError> {
    let file = File::open(path).map_err(|source| AppError::ReadFile {
        path: path.to_string(),
        source,
    })?;
    let reader = BufReader::new(file);
    let parsed_lines = reader
        .lines()
        .enumerate()
        .map(|(index, line)| -> Result<(String, LogRecord), AppError> {
            let line = line.map_err(|err| AppError::ReadFile {
                path: path.to_string(),
                source: err,
            })?;
            match parse_log_line(&line) {
                Ok(record) => Ok((line, record)),
                Err(source) => Err(AppError::ParseLine {
                    line_number: index + 1,
                    content: line,
                    source,
                }),
            }
        })
        .filter(|item| match item {
            Ok((text, record)) => filter.matches(text, record),
            Err(_) => true,
        })
        .take(max_matches.unwrap_or(usize::MAX));

    let mut matched_count = 0;
    let mut info_count = 0;
    let mut warn_count = 0;
    let mut error_count = 0;
    for parsed in parsed_lines {
        let (text, record) = parsed?;
        matched_count += 1;
        match record.level {
            LogLevel::Error => error_count += 1,
            LogLevel::Info => info_count += 1,
            LogLevel::Warn => warn_count += 1,
        }
        write_line(output, &text)?
    }
    write_line(output, format!("matched: {matched_count}").as_str())?;
    write_line(
        output,
        format!("INFO: {info_count},WARN: {warn_count},ERROR: {error_count}").as_str(),
    )?;

    Ok(())
}

fn write_line(output: &mut impl Write, text: &str) -> Result<(), AppError> {
    writeln!(output, "{text}").map_err(|err| AppError::WriteOutput { source: err })
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::scan_log_with_limit;
    use crate::{AppError, KeywordFilter};

    #[test]
    fn invalid_in_first_line() {
        let path = "fixtures/limit-0.log";
        let mut output: Vec<u8> = Vec::new();
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(0), &mut output);
        assert!(matches!(result, Ok::<(), AppError>(())));
        assert_eq!(output, b"matched: 0\nINFO: 0,WARN: 0,ERROR: 0\n");
    }

    #[test]
    fn one_unmatch_line_in_two_matched_line() {
        let path = "fixtures/limit-match-2.log";
        let mut output: Vec<u8> = Vec::new();
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(2), &mut output);
        assert!(matches!(result, Ok::<(), AppError>(())));
        assert_eq!(
            output,
            b"INFO retry request\nERROR retry failed\nmatched: 2\nINFO: 1,WARN: 0,ERROR: 1\n"
        );
    }

    #[test]
    fn one_matched_line_before_invalid() {
        let path = "fixtures/limit-parse-error-before-2.log";
        let mut output: Vec<u8> = Vec::new();
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(2), &mut output);
        assert!(matches!(result, Err(AppError::ParseLine { .. })));
        assert_eq!(output, b"INFO retry request\n");
    }

    #[test]
    fn two_matched_line_before_invalid() {
        let path = "fixtures/limit-parse-error-after-2.log";
        let mut output: Vec<u8> = Vec::new();
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(2), &mut output);
        assert!(matches!(result, Ok::<(), AppError>(())));
        assert_eq!(
            output,
            b"INFO retry request\nERROR retry failed\nmatched: 2\nINFO: 1,WARN: 0,ERROR: 1\n"
        );
    }

    struct FailingWriter;
    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("simulated write failure"))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn invalid_in_first_line_with_failed_write() {
        let path = "fixtures/limit-0.log";
        let mut output = FailingWriter;
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(0), &mut output);
        assert!(
            matches!(result, Err(AppError::WriteOutput { source }) if source.to_string() == "simulated write failure" )
        );
    }

    #[test]
    fn one_matched_line_before_invalid_with_failed_write() {
        let path = "fixtures/limit-parse-error-before-2.log";
        let mut output = FailingWriter;
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(2), &mut output);
        assert!(
            matches!(result, Err(AppError::WriteOutput { source }) if source.to_string() == "simulated write failure" )
        );
    }

    #[test]
    fn usage_format() {
        let error = AppError::Usage {
            message: "missing keyword".to_string(),
        };
        let first = format!("{error}");
        let second = format!("{error}");
        assert_eq!(first, "missing keyword".to_string());
        assert_eq!(first, second);
    }

    #[test]
    fn read_file_format() {
        let error = AppError::ReadFile {
            path: "demo.log".to_string(),
            source: std::io::Error::other("simulated read failure"),
        };
        let first = format!("{error}");
        let second = format!("{error}");
        assert_eq!(
            first,
            "read file demo.log failed: simulated read failure".to_string()
        );
        assert_eq!(second, first);
    }
}
