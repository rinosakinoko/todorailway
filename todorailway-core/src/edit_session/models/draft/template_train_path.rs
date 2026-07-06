mod for_edit;
mod mapping;
mod view;
pub(crate) use for_edit::{
    DraftTemplateBuffer, DraftTemplateSegment, DraftTemplateTimelineElement, DraftTemplateTrainPath,
};

pub use mapping::{
    DraftTemplateBufferMapping, DraftTemplateSegmentMapping, DraftTemplateTimelineElementMapping,
    DraftTemplateTrainPathMapping,
};
pub use view::{
    DraftTemplateBufferView, DraftTemplateSegmentView, DraftTemplateTimelineElementView,
    DraftTemplateTrainPathView,
};
