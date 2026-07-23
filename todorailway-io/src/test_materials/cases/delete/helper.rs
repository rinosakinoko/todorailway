use crate::{IoError, test_materials::IoTestError};

pub(crate) fn delete_assert<T: PartialEq + std::fmt::Debug>(
    delete_target: T,
    delete_result: Result<(), IoError>,
    load_result: Result<T, IoError>,
) -> Result<(), IoTestError> {
    match (delete_result, load_result) {
        (Ok(_), Err(_)) => Ok(()),
        (Ok(_), Ok(loaded)) => Err(IoTestError::AssertionFailed {
            details: format!(
                "削除後に読み込みに成功しました。正しく削除処理が行われていない可能性があります。delete_target: {:?}, loaded: {:?}",
                delete_target, loaded
            ),
            source: None,
        }),
        (Err(e), _) => Err(IoTestError::AssertionFailed {
            details: "削除処理中にエラーが発生しました".to_string(),
            source: Some(Box::new(e)),
        }),
    }
}

pub(crate) fn not_found_assert(delete_result: Result<(), IoError>) -> Result<(), IoTestError> {
    match delete_result {
        Ok(()) => Err(IoTestError::AssertionFailed {
            details: "削除処理が成功しましたが、削除対象が存在しない場合はエラーが返るはずです。"
                .to_string(),
            source: None,
        }),
        Err(e) if matches!(e.kind, crate::error::IoErrorKind::IdNotFound { .. }) => Ok(()),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: "削除処理中にエラーが発生しました".to_string(),
            source: Some(Box::new(e)),
        }),
    }
}
