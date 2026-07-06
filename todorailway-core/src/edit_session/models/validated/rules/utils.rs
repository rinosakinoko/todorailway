use chrono::TimeDelta;
use nonempty_collections::{IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use validated::Validated;

use crate::edit_session::models::validated::{
    error::ValidatedTimeDeltaError, time::ValidatedTimeDelta,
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
    vec: Vec<Validated<V, E>>,
    empty_error: E,
) -> Validated<NEVec<V>, E> {
    let nevec_paths = match NEVec::try_from_vec(vec).ok_or(empty_error) {
        Ok(nevec) => nevec,
        Err(e) => return Validated::from(Err(e)),
    };
    transpose_validated_nevec(nevec_paths)
}

fn transpose_validated_nevec<T, E>(nevec: NEVec<Validated<T, E>>) -> Validated<NEVec<T>, E> {
    let (head_v, tail_iter) = nevec.into_nonempty_iter().next();

    let tail_v: Validated<Vec<T>, E> = tail_iter.collect();

    Validated::map2(head_v, tail_v, |head, tail| {
        let mut result = NEVec::new(head);
        result.extend(tail);
        result
    })
}

#[cfg(test)]
mod transpose_tests {
    use super::*;
    use nonempty_collections::nev;

    #[test]
    fn returns_good_when_every_item_in_the_nevec_is_good() {
        // given
        let nevec = nev![
            Validated::<i32, &str>::Good(1),
            Validated::<i32, &str>::Good(2),
            Validated::<i32, &str>::Good(3)
        ];

        // when
        let result = transpose_validated_nevec(nevec);

        // then
        assert_eq!(result, Validated::Good(nev![1, 2, 3]));
    }

    #[test]
    fn returns_fail_when_the_head_in_the_nevec_is_fail() {
        // given
        let nevec = nev![
            Validated::Fail(nev!["error"]),
            Validated::Good(2),
            Validated::Good(3)
        ];

        // when
        let result = transpose_validated_nevec(nevec);

        // then
        assert_eq!(result, Validated::Fail(nev!["error"]));
    }

    #[test]
    fn returns_fail_when_some_fails_are_in_the_tail_of_the_nevec() {
        // given
        let nevec = nev![
            Validated::Good(1),
            Validated::Fail(nev!["error"]),
            Validated::Good(3)
        ];

        // when
        let result = transpose_validated_nevec(nevec);

        // then
        assert_eq!(result, Validated::Fail(nev!["error"]));
    }

    #[test]
    fn returns_fail_when_some_fails_are_in_the_tail_of_the_nevec_with_multiple_errors() {
        // given
        let nevec = nev![
            Validated::Good(1),
            Validated::Fail(nev!["error1", "error2"]),
            Validated::Good(3)
        ];

        // when
        let result = transpose_validated_nevec(nevec);

        // then
        assert_eq!(result, Validated::Fail(nev!["error1", "error2"]));
    }

    #[test]
    fn returns_fail_when_all_are_fails() {
        // given
        let nevec = nev![
            Validated::<i32, &str>::Fail(nev!["error0"]),
            Validated::<i32, &str>::Fail(nev!["error1", "error2"]),
            Validated::<i32, &str>::Fail(nev!["error3"])
        ];

        // when
        let result = transpose_validated_nevec(nevec);

        // then
        assert_eq!(
            result,
            Validated::Fail(nev!["error0", "error1", "error2", "error3"])
        );
    }

    #[test]
    fn returns_good_when_head_is_good_and_tail_is_empty() {
        // given
        let nevec = nev![Validated::<i32, &str>::Good(1)];

        // when
        let result = transpose_validated_nevec(nevec);

        // then
        assert_eq!(result, Validated::Good(nev![1]));
    }

    #[test]
    fn returns_fail_when_head_is_fail_and_tail_is_empty() {
        // given
        let nevec = nev![Validated::<i32, &str>::Fail(nev!["error"]),];

        // when
        let result = transpose_validated_nevec(nevec);

        // then
        assert_eq!(result, Validated::Fail(nev!["error"]));
    }
}
