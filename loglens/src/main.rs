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
use crate::model::LogLevel;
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
    let file = File::open(path).map_err(|source| AppError::ReadFile {
        path: path.to_string(),
        source,
    })?;
    let reader = BufReader::new(file);
    let mut matched_count = 0;
    let mut info_count = 0;
    let mut warn_count = 0;
    let mut error_count = 0;

    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|source| AppError::ReadFile {
            path: path.to_string(),
            source,
        })?;
        match parse_log_line(&line) {
            //改写为 cargo clippy 推荐方式，但是注意此时要注意，增加下面的 Some/Ok(_)
            //这里 Some/Ok 和 if 组成一起，所以，如果匹配到了 Some/Ok(record)，但是 ide 对于 if 这边提示有未匹配上的 arm，说明是一个没有匹配上的 Some/Ok 逻辑，因此要有一个 Some/Ok(_) 承接这个分支，或者给 None/Err 改成 _ 。
            Ok(record) if filter.matches(&line, &record) => {
                matched_count += 1;
                match record.level {
                    LogLevel::Info => info_count += 1,
                    LogLevel::Warn => warn_count += 1,
                    LogLevel::Error => error_count += 1,
                }
                println!("{line}")
            }
            Ok(_) => {}
            Err(source) => {
                return Result::Err(AppError::ParseLine {
                    line_number: index + 1,
                    content: line,
                    source,
                });
            }
        }
    }
    println!("matched: {matched_count}");
    println!("INFO: {info_count},WARN: {warn_count},ERROR: {error_count}");
    Ok(())
}
