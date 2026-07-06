pub(crate) mod domain {
    use chrono::TimeDelta;
    use nonempty_collections::{nev, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
    use todorailway_types::TrainType;
    use validated::Validated;

    use crate::edit_session::{
        models::validated::{
            error::TrainPathValidationError, schedule::ValidatedTimelineElement,
            time::ValidatedTimeDelta, utils::transpose_validated_nevec,
        },
        DraftTimelineElement,
    };

    pub(crate) fn name_exists(name: Option<String>) -> Result<String, TrainPathValidationError> {
        name.ok_or(TrainPathValidationError::NotNamed)
    }

    pub(crate) fn train_type_exists(
        train_type: Option<TrainType>,
    ) -> Result<TrainType, TrainPathValidationError> {
        train_type.ok_or(TrainPathValidationError::WithoutTrainType)
    }

    pub(crate) fn validate_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTimelineElement>,
    ) -> Validated<NEVec<ValidatedTimelineElement>, TrainPathValidationError> {
        let nonempty = match non_empty_timeline_elements(timeline_elements) {
            Ok(n) => n,
            Err(e) => return Validated::Fail(nev![e]),
        };

        parse_timeline_elements(nonempty)
    }

    fn non_empty_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTimelineElement>,
    ) -> Result<NEVec<DraftTimelineElement>, TrainPathValidationError> {
        match NEVec::try_from_vec(timeline_elements.collect()) {
            Some(non_empty) => Ok(non_empty),
            None => Err(TrainPathValidationError::EmptyTrainPath),
        }
    }

    fn parse_timeline_elements(
        timeline_elements: NEVec<DraftTimelineElement>,
    ) -> Validated<NEVec<ValidatedTimelineElement>, TrainPathValidationError> {
        let validate_result: NEVec<Validated<_, _>> = timeline_elements
            .into_nonempty_iter()
            .enumerate()
            .map(|(i, elem)| {
                ValidatedTimelineElement::from_draft(&elem).map_err(|errs| {
                    // Validated<T,E>のEがNEVec<E>なので、index付きのエラーに変換する
                    errs.into_nonempty_iter()
                        .map(|e| TrainPathValidationError::TimelineElement {
                            index: i,
                            source: e,
                        })
                        .collect()
                })
            })
            .collect();

        transpose_validated_nevec(validate_result)
    }

    pub(crate) fn train_path_duration_is_invalid<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTimelineElement>,
    ) -> Result<ValidatedTimeDelta, TrainPathValidationError> {
        let total_duration = timeline_elements
            .map(|elem| elem.segment().duration() + elem.buffer().duration())
            .sum::<TimeDelta>();

        ValidatedTimeDelta::new(total_duration)
            .map_err(TrainPathValidationError::InvalidTotalDuration)
    }
}

pub(crate) mod template {

    use chrono::TimeDelta;
    use nonempty_collections::{nev, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
    use todorailway_types::TrainType;
    use validated::Validated;

    use crate::edit_session::{
        models::validated::{time::ValidatedTimeDelta, utils::transpose_validated_nevec},
        DraftTemplateTimelineElement, TemplateTrainPathValidationError,
        ValidatedTemplateTimelineElement,
    };

    pub(crate) fn name_exists(
        name: Option<String>,
    ) -> Result<String, TemplateTrainPathValidationError> {
        name.ok_or(TemplateTrainPathValidationError::NotNamed)
    }

    pub(crate) fn train_type_exists(
        train_type: Option<TrainType>,
    ) -> Result<TrainType, TemplateTrainPathValidationError> {
        train_type.ok_or(TemplateTrainPathValidationError::WithoutTrainType)
    }

    pub(crate) fn validate_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTemplateTimelineElement>,
    ) -> Validated<NEVec<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        let nonempty = match non_empty_timeline_elements(timeline_elements) {
            Ok(n) => n,
            Err(e) => return Validated::Fail(nev![e]),
        };

        parse_timeline_elements(nonempty)
    }

    fn non_empty_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTemplateTimelineElement>,
    ) -> Result<NEVec<DraftTemplateTimelineElement>, TemplateTrainPathValidationError> {
        match NEVec::try_from_vec(timeline_elements.collect()) {
            Some(non_empty) => Ok(non_empty),
            None => Err(TemplateTrainPathValidationError::EmptyTrainPath),
        }
    }

    fn parse_timeline_elements(
        timeline_elements: NEVec<DraftTemplateTimelineElement>,
    ) -> Validated<NEVec<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        let validate_result: NEVec<Validated<_, _>> = timeline_elements
            .into_nonempty_iter()
            .enumerate()
            .map(|(i, elem)| {
                ValidatedTemplateTimelineElement::from_draft(&elem).map_err(|errs| {
                    // Validated<T,E>のEがNEVec<E>なので、index付きのエラーに変換する
                    errs.into_nonempty_iter()
                        .map(|e| TemplateTrainPathValidationError::TimelineElement {
                            index: i,
                            source: e,
                        })
                        .collect()
                })
            })
            .collect();

        transpose_validated_nevec(validate_result)
    }

    pub(crate) fn train_path_duration_is_invalid<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTemplateTimelineElement>,
    ) -> Result<ValidatedTimeDelta, TemplateTrainPathValidationError> {
        let total_duration = timeline_elements
            .map(|elem| elem.segment().duration() + elem.buffer().duration())
            .sum::<TimeDelta>();

        ValidatedTimeDelta::new(total_duration)
            .map_err(TemplateTrainPathValidationError::InvalidTotalDuration)
    }
}
