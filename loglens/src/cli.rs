use crate::model::LogLevel;
use crate::parser::parse_log_level;
#[derive(Debug, PartialEq)]
pub(crate) struct CliOptions {
    pub(crate) path: String,
    pub(crate) keyword: String,
    pub(crate) config_path: Option<String>,
    pub(crate) ignore_case: Option<bool>,
    pub(crate) level: Option<LogLevel>,
    pub(crate) time_range: Option<(u64, u64)>,
}
#[derive(Debug, PartialEq)]
pub(crate) enum CliAction {
    Help,
    Run(CliOptions),
}
#[derive(Debug, PartialEq)]
pub(crate) struct CliError {
    pub(crate) message: String,
}

impl CliOptions {
    pub(crate) fn parse(mut args: impl Iterator<Item = String>) -> Result<CliAction, CliError> {
        let path = match args.next() {
            Some(help) if help == "--help" => {
                return Ok(CliAction::Help);
            }
            Some(path) => path,
            None => {
                return Err(CliError {
                    message: "pls input file path".to_string(),
                });
            }
        };

        let keyword = match args.next() {
            Some(keyword) => keyword,
            None => {
                return Err(CliError {
                    message: "pls input filter".to_string(),
                });
            }
        };

        let mut options = CliOptions {
            path,
            keyword,
            config_path: None,
            ignore_case: None,
            level: None,
            time_range: None,
        };

        let mut begin = None;
        let mut end = None;
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--ignore-case" => options.ignore_case = Some(true),
                "--config" => {
                    options.config_path = Some(parse_string_cmd(args.next(), "config file path")?)
                }
                "--level" => {
                    options.level = parse_string_cmd(args.next(), "level")
                        .and_then(|level| {
                            parse_log_level(&level).ok_or_else(|| CliError {
                                message: format!("unknown level {level}"),
                            })
                        })
                        .map(Some)?;
                }
                "--begin" => {
                    begin = Some(parse_time(args.next(), "begin")?);
                }
                "--end" => {
                    end = Some(parse_time(args.next(), "end")?);
                }
                _ => {
                    return Err(CliError {
                        message: format!("unknown flag: {arg}"),
                    });
                }
            }
        }
        match (begin, end) {
            (None, None) => {}
            (Some(_), None) => {
                return Err(CliError {
                    message: "pls input end time".to_string(),
                });
            }
            (None, Some(_)) => {
                return Err(CliError {
                    message: "pls input begin time".to_string(),
                });
            }
            (Some(begin), Some(end)) => {
                if begin > end {
                    return Err(CliError {
                        message: "begin must be less than or equal to end".to_string(),
                    });
                }
                options.time_range = Some((begin, end))
            }
        }

        Ok(CliAction::Run(options))
    }
}

fn parse_string_cmd(cmd_str: Option<String>, desc: &str) -> Result<String, CliError> {
    match cmd_str {
        Some(cmd_str) => Ok(cmd_str),
        None => Err(CliError {
            message: format!("pls input {desc}"),
        }),
    }
}

fn parse_time(time_str: Option<String>, desc: &str) -> Result<u64, CliError> {
    match time_str {
        Some(time_str) => {
            let parse_result = time_str.parse::<u64>();
            match parse_result {
                Ok(result) => Ok(result),
                Err(_) => Err(CliError {
                    message: format!("{desc} is not valid u64 digits,input is {time_str}"),
                }),
            }
        }
        None => Err(CliError {
            message: format!("pls input {desc} time"),
        }),
    }
}

#[cfg(test)]
mod test {
    use super::{CliAction, CliError, CliOptions};
    use crate::model::LogLevel;

    #[test]
    fn test_parse_help() {
        let args = vec![String::from("--help")];
        let result = CliOptions::parse(args.into_iter());
        assert!(matches!(result, Ok(CliAction::Help)));
    }

    #[test]
    fn test_parse_help_with_other_flag() {
        let args = vec![String::from("--help"), String::from("--config")];
        let result = CliOptions::parse(args.into_iter());
        assert!(matches!(result, Ok(CliAction::Help)));
    }

    #[test]
    fn test_parse_empty() {
        let args: Vec<String> = vec![];
        let result = CliOptions::parse(args.into_iter());
        assert!(matches!(
            result,
            Err(CliError { message }) if message == "pls input file path"
        ));
    }

    #[test]
    fn test_parse_only_file_path() {
        let args: Vec<String> = vec![String::from("xxx/yyyy/zzzz.log")];
        let result = CliOptions::parse(args.into_iter());
        assert!(matches!(
            result,
            Err(CliError { message }) if message == "pls input filter"
        ));
    }

    #[test]
    fn test_parse_file_path_keyword() {
        let args: Vec<String> = vec![String::from("xxx/yyyy/zzz.log"), String::from("retry")];
        let result = CliOptions::parse(args.into_iter());
        assert!(matches!(
            result,
            Ok(CliAction::Run(CliOptions { path, keyword, config_path:None, ignore_case:None, level:None, time_range:None,  }) ) if path=="xxx/yyyy/zzz.log" && keyword == "retry"
        ));
    }

    #[test]
    fn test_full_param() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--ignore-case"),
            String::from("--config"),
            String::from("absent.conf"),
            String::from("--level"),
            String::from("WARN"),
            String::from("--begin"),
            String::from("100"),
            String::from("--end"),
            String::from("200"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Ok(CliAction::Run(CliOptions {
                path: "xxx/yyyy/zzz.log".to_string(),
                keyword: "retry".to_string(),
                config_path: Some("absent.conf".to_string()),
                ignore_case: Some(true),
                level: Some(LogLevel::Warn),
                time_range: Some((100, 200)),
            }))
        )
    }

    #[test]
    fn test_full_param_other_order() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--end"),
            String::from("200"),
            String::from("--ignore-case"),
            String::from("--config"),
            String::from("absent.conf"),
            String::from("--level"),
            String::from("WARN"),
            String::from("--begin"),
            String::from("100"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Ok(CliAction::Run(CliOptions {
                path: "xxx/yyyy/zzz.log".to_string(),
                keyword: "retry".to_string(),
                config_path: Some("absent.conf".to_string()),
                ignore_case: Some(true),
                level: Some(LogLevel::Warn),
                time_range: Some((100, 200)),
            }))
        )
    }

    #[test]
    fn test_only_config_path() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--config"),
            String::from("absent.conf"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Ok(CliAction::Run(CliOptions {
                path: "xxx/yyyy/zzz.log".to_string(),
                keyword: "retry".to_string(),
                config_path: Some("absent.conf".to_string()),
                ignore_case: None,
                level: None,
                time_range: None,
            }))
        )
    }

    #[test]
    fn test_bad_flag() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--config"),
            String::from("absent.conf"),
            String::from("--bad"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "unknown flag: --bad".to_string()
            })
        )
    }
    #[test]
    fn test_no_config_path() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--config"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "pls input config file path".to_string()
            })
        )
    }
    #[test]
    fn test_no_level() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--level"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "pls input level".to_string()
            })
        )
    }
    #[test]
    fn test_no_begin_value() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--begin"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "pls input begin time".to_string()
            })
        )
    }
    #[test]
    fn test_no_end_value() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--end"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "pls input end time".to_string()
            })
        )
    }
    #[test]
    fn test_unknown_level() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--level"),
            String::from("DEBUG"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "unknown level DEBUG".to_string()
            })
        )
    }

    #[test]
    fn test_err_begin() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--begin"),
            String::from("abc"),
            String::from("--end"),
            String::from("200"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "begin is not valid u64 digits,input is abc".to_string()
            })
        )
    }

    #[test]
    fn test_err_end() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--end"),
            String::from("abc"),
            String::from("--begin"),
            String::from("200"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "end is not valid u64 digits,input is abc".to_string()
            })
        )
    }
    #[test]
    fn test_begin_lack_end() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--begin"),
            String::from("100"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "pls input end time".to_string()
            })
        )
    }

    #[test]
    fn test_end_lack_begin() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--end"),
            String::from("200"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "pls input begin time".to_string()
            })
        )
    }

    #[test]
    fn test_equal_begin_end() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--end"),
            String::from("200"),
            String::from("--begin"),
            String::from("200"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Ok(CliAction::Run(CliOptions {
                path: "xxx/yyyy/zzz.log".to_string(),
                keyword: "retry".to_string(),
                config_path: None,
                ignore_case: None,
                level: None,
                time_range: Some((200, 200)),
            }))
        )
    }

    #[test]
    fn test_end_lt_begin() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--end"),
            String::from("100"),
            String::from("--begin"),
            String::from("200"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "begin must be less than or equal to end".to_string()
            })
        )
    }

    #[test]
    fn test_flag_last_win() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--ignore-case"),
            String::from("--config"),
            String::from("sadfasfd.conf"),
            String::from("--config"),
            String::from("absent.conf"),
            String::from("--level"),
            String::from("ERROR"),
            String::from("--level"),
            String::from("WARN"),
            String::from("--begin"),
            String::from("500"),
            String::from("--begin"),
            String::from("100"),
            String::from("--end"),
            String::from("600"),
            String::from("--end"),
            String::from("200"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Ok(CliAction::Run(CliOptions {
                path: "xxx/yyyy/zzz.log".to_string(),
                keyword: "retry".to_string(),
                config_path: Some("absent.conf".to_string()),
                ignore_case: Some(true),
                level: Some(LogLevel::Warn),
                time_range: Some((100, 200)),
            }))
        )
    }

    #[test]
    fn test_each_level_valid() {
        let args = vec![
            String::from("xxx/yyyy/zzz.log"),
            String::from("retry"),
            String::from("--level"),
            String::from("DEBUG"),
            String::from("--level"),
            String::from("INFO"),
        ];
        let result = CliOptions::parse(args.into_iter());
        assert_eq!(
            result,
            Err(CliError {
                message: "unknown level DEBUG".to_string()
            })
        )
    }
}
