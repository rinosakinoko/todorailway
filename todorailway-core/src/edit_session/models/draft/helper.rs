/// エラーは `len` , `index` の順で渡すこと
pub(crate) fn insert<T, F, E>(
    vec: &mut Vec<T>,
    index: usize,
    element: T,
    out_of_range_error: F,
) -> Result<(), E>
where
    F: FnOnce(usize, usize) -> E,
{
    if index > vec.len() {
        return Err(out_of_range_error(vec.len(), index));
    }
    vec.insert(index, element);
    Ok(())
}

pub(crate) fn remove<T, F, E>(
    vec: &mut Vec<T>,
    index: usize,
    out_of_range_error: F,
) -> Result<(), E>
where
    F: FnOnce(usize, usize) -> E,
{
    if index >= vec.len() {
        return Err(out_of_range_error(vec.len(), index));
    }
    vec.remove(index);
    Ok(())
}

pub(crate) fn reorder<T, F, E>(
    vec: &mut Vec<T>,
    from: usize,
    to: usize,
    out_of_range_error: F,
) -> Result<(), E>
where
    F: FnOnce(usize, usize) -> E,
{
    if from >= vec.len() || to >= vec.len() {
        return Err(out_of_range_error(vec.len(), from.max(to)));
    }
    let element = vec.remove(from);
    vec.insert(to, element);
    Ok(())
}

#[cfg(test)]
mod _test {
    use super::*;
    fn out_of_range_error(len: usize, index: usize) -> String {
        format!("Index {} is out of range for length {}", index, len)
    }
    #[test]
    fn insert_works() {
        // given
        let mut vec = vec!["a", "b", "c"];

        // when
        let result = insert(&mut vec, 1, "d", out_of_range_error);

        // then
        assert!(result.is_ok());
        assert_eq!(vec, vec!["a", "d", "b", "c"]);
    }

    #[test]
    fn cannot_insert_out_of_range() {
        // given
        let mut vec = vec!["a", "b", "c"];

        // when
        let result = insert(&mut vec, 5, "d", out_of_range_error);

        // then
        assert!(result.is_err());
    }

    #[test]
    fn remove_works() {
        // given
        let mut vec = vec!["a", "b", "c"];

        // when
        let result = remove(&mut vec, 1, out_of_range_error);

        // then
        assert!(result.is_ok());
        assert_eq!(vec, vec!["a", "c"]);
    }

    #[test]
    fn cannot_remove_out_of_range() {
        // given
        let mut vec = vec!["a", "b", "c"];

        // when
        let result = remove(&mut vec, 4, out_of_range_error);

        // then
        assert!(result.is_err());
    }

    #[test]
    fn reorder_backward_works() {
        // given
        let mut vec = vec!["a", "b", "c", "d"];

        // when
        let result = reorder(&mut vec, 0, 2, out_of_range_error);

        // then
        assert!(result.is_ok());
        let expected = ["b", "c", "a", "d"];
        assert_eq!(vec, expected);
    }

    #[test]
    fn reorder_forward_works() {
        // given
        let mut vec = vec!["a", "b", "c", "d"];
        // when
        let result = reorder(&mut vec, 2, 0, out_of_range_error);
        // then
        assert!(result.is_ok());
        let expected = ["c", "a", "b", "d"];
        assert_eq!(vec, expected);
    }

    #[test]
    fn cannot_reorder_out_of_range() {
        // given
        let mut vec = vec!["a", "b", "c", "d"];

        // when
        let result = reorder(&mut vec, 0, 4, out_of_range_error);

        // then
        assert!(result.is_err());
    }
}
