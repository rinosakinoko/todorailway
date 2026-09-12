use crate::test_materials::IoTestError;

pub(crate) fn custom_assert<T>(original: T, loaded: T) -> Result<(), IoTestError>
where
    T: PartialEq + std::fmt::Debug,
{
    if original == loaded {
        Ok(())
    } else {
        Err(IoTestError::AssertionFailed {
            details: format!(
                "保存したものと読み込んだもの一致しません。が正常にUpsertされなかった可能性があります。expected:{:?}, found:{:?}",
                original, loaded
            ),
            source: None,
        })
    }
}
