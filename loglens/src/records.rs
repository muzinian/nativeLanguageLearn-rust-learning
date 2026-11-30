use crate::model::LogRecord;

pub(crate) struct LogRecords {
    records: Vec<LogRecord>,
}

impl LogRecords {
    pub(crate) fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }
    pub(crate) fn push(&mut self, record: LogRecord) {
        self.records.push(record);
    }
    pub(crate) fn len(&self) -> usize {
        self.records.len()
    }
    pub(crate) fn get(&self, index: usize) -> Option<&LogRecord> {
        self.records.get(index)
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, LogRecord> {
        self.records.iter()
    }

    pub(crate) fn into_vec(self) -> Vec<LogRecord> {
        self.records
    }
}

impl<'a> IntoIterator for &'a LogRecords {
    type Item = &'a LogRecord;
    type IntoIter = std::slice::Iter<'a, LogRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Default for LogRecords {
    fn default() -> Self {
        LogRecords::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        model::{LogLevel, LogRecord},
        records::LogRecords,
    };

    #[test]
    fn init_len_equal_zero() {
        let log_records = LogRecords::new();
        assert_eq!(log_records.len(), 0);
        assert_eq!(log_records.get(0), None);
    }

    #[test]
    fn push_2_item_with_order() {
        let log_records = create_test_data();
        assert_eq!(log_records.len(), 2);
        assert_eq!(
            log_records.get(0),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "first".to_string(),
            })
        );
        assert_eq!(
            log_records.get(1),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "second".to_string(),
            })
        );
        assert_eq!(log_records.get(2), None);
    }

    #[test]
    fn iter_order() {
        let log_records = create_test_data();
        let mut record_vec = vec![];
        for record in log_records.iter() {
            record_vec.push(record);
        }
        assert_eq!(log_records.len(), 2);
        assert_eq!(
            log_records.get(0),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "first".to_string(),
            })
        );

        assert_eq!(
            record_vec.first().copied(),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "first".to_string(),
            })
        );

        assert_eq!(
            record_vec.get(1).copied(),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "second".to_string(),
            })
        );
        assert_eq!(record_vec.len(), 2);

        let empty_record = LogRecords::new();
        assert_eq!(empty_record.get(0), None);
        assert_eq!(empty_record.iter().next(), None);
    }

    #[test]
    fn for_self() {
        let log_records = create_test_data();
        let mut records_vec = vec![];
        for record in &log_records {
            records_vec.push(record);
        }
        assert_eq!(
            records_vec.first().copied(),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "first".to_string(),
            })
        );

        assert_eq!(
            records_vec.get(1).copied(),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "second".to_string(),
            })
        );
        assert_eq!(records_vec.len(), 2);
        assert_eq!(log_records.len(), 2);
        assert_eq!(
            log_records.get(0),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "first".to_string(),
            })
        );

        let mut count = 0;
        let empty_records = LogRecords::new();
        for _ in &empty_records {
            count += 1;
        }
        assert_eq!(count, 0);
    }

    fn create_test_data() -> LogRecords {
        let mut data = LogRecords::new();
        data.push(LogRecord {
            unix_timestamp_seconds: None,
            level: LogLevel::Info,
            message: "first".to_string(),
        });
        data.push(LogRecord {
            unix_timestamp_seconds: None,
            level: LogLevel::Info,
            message: "second".to_string(),
        });
        data
    }

    #[test]
    fn create_default_zero_records() {
        let mut log_records = LogRecords::default();
        assert_eq!(log_records.len(), 0);
        assert_eq!(log_records.get(0), None);
        log_records.push(LogRecord {
            unix_timestamp_seconds: None,
            level: LogLevel::Info,
            message: "first".to_string(),
        });
        assert_eq!(log_records.len(), 1);
        assert_eq!(
            log_records.get(0),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "first".to_string(),
            })
        );
    }

    #[test]
    fn into_vec_test() {
        let empty_records = LogRecords::default();
        let empty_records_vec = empty_records.into_vec();
        assert_eq!(empty_records_vec.len(), 0);
        let log_records = create_test_data();
        let log_records_vec = log_records.into_vec();
        assert_eq!(log_records_vec.len(), 2);
        assert_eq!(
            log_records_vec.first(),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "first".to_string(),
            })
        );

        assert_eq!(
            log_records_vec.get(1),
            Some(&LogRecord {
                unix_timestamp_seconds: None,
                level: LogLevel::Info,
                message: "second".to_string(),
            })
        );
    }
}
