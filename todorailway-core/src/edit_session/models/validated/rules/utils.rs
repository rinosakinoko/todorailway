use chrono::TimeDelta;
use nonempty_collections::{nev, IntoNonEmptyIterator, NEVec, NonEmptyIterator};

use crate::edit_session::{
    models::validated::{error::ValidatedTimeDeltaError, time::ValidatedTimeDelta},
    MEResult,
};

pub(crate) fn total_duration_is_invalid<E, F>(
    durations: impl Iterator<Item = TimeDelta>,
    invalid_duration_error: F,
) -> Result<ValidatedTimeDelta, E>
where
    F: FnOnce(ValidatedTimeDeltaError) -> E,
{
    let total_duration = durations.sum::<TimeDelta>();

    ValidatedTimeDelta::new(total_duration).map_err(invalid_duration_error)
}

pub(crate) fn ensure_non_empty<V, E>(
    vec: Vec<Result<V, E>>,
    empty_error: E,
) -> MEResult<NEVec<V>, E> {
    let nevec_paths = match NEVec::try_from_vec(vec).ok_or(empty_error) {
        Ok(nevec) => nevec,
        Err(e) => return Err(nev![e].into()),
    };
    transpose_results_to_meresult_nevec(nevec_paths)
}

fn transpose_results_to_meresult_nevec<T, E>(nevec: NEVec<Result<T, E>>) -> MEResult<NEVec<T>, E> {
    let (head, tail_iter) = nevec.into_nonempty_iter().next();

    match head {
        Ok(h_val) => {
            let mut oks = Vec::new();
            let mut errs = Vec::new();

            for item in tail_iter {
                match item {
                    Ok(val) => oks.push(val),
                    Err(e) => errs.push(e),
                }
            }
            if let Some(errs) = NEVec::try_from_vec(errs) {
                Err(errs.into())
            } else {
                let mut vals = nev![h_val];
                vals.extend(oks);
                Ok(vals)
            }
        }
        Err(h_e) => {
            let mut errs = nev![h_e];
            for item in tail_iter {
                if let Err(e) = item {
                    errs.push(e);
                }
            }
            Err(errs.into())
        }
    }
}

#[cfg(test)]
mod transpose_tests {
    use super::*;
    use nonempty_collections::nev;

    #[test]
    fn returns_good_when_every_item_in_the_nevec_is_good() {
        // given
        let nevec = nev![
            Result::<i32, &str>::Ok(1),
            Result::<i32, &str>::Ok(2),
            Result::<i32, &str>::Ok(3)
        ];

        // when
        let result = transpose_results_to_meresult_nevec(nevec);

        // then
        assert_eq!(result, Ok(nev![1, 2, 3]));
    }

    #[test]
    fn returns_fail_when_the_head_in_the_nevec_is_fail() {
        // given
        let nevec = nev![
            Result::<i32, &str>::Err("error"),
            Result::<i32, &str>::Ok(2),
            Result::<i32, &str>::Ok(3)
        ];

        // when
        let result = transpose_results_to_meresult_nevec(nevec);

        // then
        assert_eq!(result, Err(nev!["error"].into()));
    }

    #[test]
    fn returns_fail_when_some_fails_are_in_the_tail_of_the_nevec() {
        // given
        let nevec = nev![
            Result::<i32, &str>::Ok(1),
            Result::<i32, &str>::Err("error"),
            Result::<i32, &str>::Ok(3)
        ];

        // when
        let result = transpose_results_to_meresult_nevec(nevec);

        // then
        assert_eq!(result, Err(nev!["error"].into()));
    }

    #[test]
    fn returns_fail_when_some_fails_are_in_the_tail_of_the_nevec_with_multiple_errors() {
        // given
        let nevec = nev![
            Result::<i32, &str>::Ok(1),
            Result::<i32, &str>::Err("error1"),
            Result::<i32, &str>::Err("error2"),
            Result::<i32, &str>::Ok(3)
        ];

        // when
        let result = transpose_results_to_meresult_nevec(nevec);

        // then
        assert_eq!(result, Err(nev!["error1", "error2"].into()));
    }

    #[test]
    fn returns_fail_when_all_are_fails() {
        // given
        let nevec = nev![
            Result::<i32, &str>::Err("error0"),
            Result::<i32, &str>::Err("error1"),
            Result::<i32, &str>::Err("error2"),
            Result::<i32, &str>::Err("error3")
        ];

        // when
        let result = transpose_results_to_meresult_nevec(nevec);

        // then
        assert_eq!(
            result,
            Err(nev!["error0", "error1", "error2", "error3"].into())
        );
    }

    #[test]
    fn returns_good_when_head_is_good_and_tail_is_empty() {
        // given
        let nevec = nev![Result::<i32, &str>::Ok(1)];

        // when
        let result = transpose_results_to_meresult_nevec(nevec);

        // then
        assert_eq!(result, Ok(nev![1]));
    }

    #[test]
    fn returns_fail_when_head_is_fail_and_tail_is_empty() {
        // given
        let nevec = nev![Result::<i32, &str>::Err("error"),];

        // when
        let result = transpose_results_to_meresult_nevec(nevec);

        // then
        assert_eq!(result, Err(nev!["error"].into()));
    }
}
