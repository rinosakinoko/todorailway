pub(crate) mod domain {
    use nonempty_collections::{IntoNonEmptyIterator, NEVec, NonEmptyIterator};
    use todorailway_types::TrainType;
    use validated::Validated;

    use crate::edit_session::{
        models::validated::{
            error::TrainPathValidationError,
            rules::utils::{ensure_non_empty, total_duration_is_invalid},
            schedule::ValidatedTimelineElement,
            time::ValidatedTimeDelta,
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

    pub(crate) fn parse_timeline_elements<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTimelineElement>,
    ) -> Validated<NEVec<ValidatedTimelineElement>, TrainPathValidationError> {
        let validateds: Vec<Validated<_, _>> = timeline_elements
            .enumerate()
            .map(|(i, elem)| {
                ValidatedTimelineElement::from_draft(elem).map_err(|errs| {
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

        ensure_non_empty(validateds, TrainPathValidationError::EmptyTrainPath)
    }

    pub(crate) fn train_path_duration_is_invalid<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTimelineElement>,
    ) -> Result<ValidatedTimeDelta, TrainPathValidationError> {
        total_duration_is_invalid(
            timeline_elements.map(|elem| elem.segment().duration() + elem.buffer().duration()),
            TrainPathValidationError::InvalidTotalDuration,
        )
    }
}

pub(crate) mod template {

    use nonempty_collections::{IntoNonEmptyIterator, NEVec, NonEmptyIterator};
    use todorailway_types::TrainType;
    use validated::Validated;

    use crate::edit_session::{
        models::validated::{
            rules::utils::{ensure_non_empty, total_duration_is_invalid},
            time::ValidatedTimeDelta,
        },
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

    pub(crate) fn parse_timeline_elements<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTemplateTimelineElement>,
    ) -> Validated<NEVec<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        let validateds: Vec<Validated<_, _>> = timeline_elements
            .enumerate()
            .map(|(i, elem)| {
                ValidatedTemplateTimelineElement::from_draft(elem).map_err(|errs| {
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

        ensure_non_empty(validateds, TemplateTrainPathValidationError::EmptyTrainPath)
    }

    pub(crate) fn train_path_duration_is_invalid<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTemplateTimelineElement>,
    ) -> Result<ValidatedTimeDelta, TemplateTrainPathValidationError> {
        total_duration_is_invalid(
            timeline_elements.map(|elem| elem.segment().duration() + elem.buffer().duration()),
            TemplateTrainPathValidationError::InvalidTotalDuration,
        )
    }
}
