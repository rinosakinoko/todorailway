use crate::{IoError, test_materials::IoTestError};

pub(crate) fn load_assert<T>(original: T, loaded: Result<T, IoError>) -> Result<(), IoTestError>
where
    T: PartialEq + std::fmt::Debug,
{
    let loaded = match loaded {
        Ok(l) => l,
        Err(e) => {
            return Err(IoTestError::AssertionFailed {
                details: "読み込み操作がエラーになりました。".to_string(),
                source: Some(Box::new(e)),
            });
        }
    };

    if original == loaded {
        Ok(())
    } else {
        Err(IoTestError::AssertionFailed {
            details: format!(
                "保存したものと読み込んだもの一致しません。が正常にLoadされなかった可能性があります。expected:{:?}, found:{:?}",
                original, loaded
            ),
            source: None,
        })
    }
}

pub(crate) fn not_found_assert<T>(load_result: Result<T, IoError>) -> Result<(), IoTestError>
where
    T: PartialEq + std::fmt::Debug,
{
    match load_result {
        Ok(loaded) => Err(IoTestError::AssertionFailed {
            details: format!(
                "読み込み処理が成功しましたが、対象が存在しない場合はエラーが返るはずです。loaded: {:?}",
                loaded
            ),
            source: None,
        }),
        Err(e) if matches!(e.kind, crate::error::IoErrorKind::IdNotFound { .. }) => Ok(()),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: "読み込み処理中にエラーが発生しました".to_string(),
            source: Some(Box::new(e)),
        }),
    }
}
