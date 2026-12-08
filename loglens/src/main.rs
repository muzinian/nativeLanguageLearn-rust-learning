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
use std::io::{BufRead, BufReader};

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
}

fn main() {
    match run() {
        Ok(()) => {}
        Err(err) => match err {
            AppError::Usage { message } => {
                eprintln!("{message}");
                std::process::exit(2);
            }
            AppError::ReadFile { path, source } => {
                eprintln!("read file {path} failed: {source}");
                std::process::exit(1);
            }
            AppError::ParseLine {
                line_number,
                content,
                source,
            } => {
                eprintln!("parse line {line_number} failed: {content}; reason: {source:?}");
                std::process::exit(3);
            }
        },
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
    let help_message = "Usage: loglens <LOG_FILE> <KEYWORD> [--config <CONFIG_FILE>] [--ignore-case] [--level <LOG_LEVEL>] [--begin <UNIX_SECONDS>] [--end <UNIX_SECONDS>]\n\nLog format: LEVEL message/unix_seconds LEVEL message/RFC3339 LEVEL message\nLEVEL: INFO, WARN, or ERROR\n\nExit codes: 1 read error, 2 usage error, 3 parse error";
    println!("{help_message}");
}

fn scan_log(path: &str, filter: &impl Filter) -> Result<(), AppError> {
    scan_log_with_limit(path, filter, None)
}

fn scan_log_with_limit(
    path: &str,
    filter: &impl Filter,
    max_matches: Option<usize>,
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
        println!("{text}")
    }
    println!("matched: {matched_count}");
    println!("INFO: {info_count},WARN: {warn_count},ERROR: {error_count}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::scan_log_with_limit;
    use crate::{AppError, KeywordFilter};

    #[test]
    fn invalid_in_first_line() {
        let path = "fixtures/limit-0.log";
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(0));
        assert!(matches!(result, Ok::<(), AppError>(())));
    }

    #[test]
    fn one_unmatch_line_in_two_matched_line() {
        let path = "fixtures/limit-match-2.log";
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(2));
        assert!(matches!(result, Ok::<(), AppError>(())));
    }

    #[test]
    fn one_matched_line_before_invalid() {
        let path = "fixtures/limit-parse-error-before-2.log";
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(2));
        assert!(matches!(result, Err(AppError::ParseLine { .. })));
    }

    #[test]
    fn two_matched_line_before_invalid() {
        let path = "fixtures/limit-parse-error-after-2.log";
        let keyword_filter = KeywordFilter::new("retry".to_string(), true);
        let result = scan_log_with_limit(path, &keyword_filter, Some(2));
        assert!(matches!(result, Ok::<(), AppError>(())));
    }
}
