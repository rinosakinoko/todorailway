use super::*;

pub(crate) fn template_train_path_edit_command_contracts_into_core(
    command: cont::TemplateTrainPathEditCommand,
) -> core::EditCommandForTemplateTrainPath {
    type C = cont::TemplateTrainPathEditCommand;
    type Core = core::EditCommandForTemplateTrainPath;
    match command {
        C::SetName { name } => Core::SetName(name),
        C::SetTrainType { train_type } => Core::SetTrainType(train_type),
        C::PushTimelineElement => Core::PushTimelineElement,
        C::InsertTimelineElement { index } => Core::InsertTimelineElement { index },
        C::ReorderTimelineElement {
            from_index,
            to_index,
        } => Core::ReorderTimelineElement {
            from_index,
            to_index,
        },
        C::RemoveTimelineElement { index } => Core::RemoveTimelineElement { index },
        C::EditTimelineElement { index, command } => Core::EditTimelineElement {
            index,
            command: timeline_element_edit_command_contracts_into_core(command),
        },
    }
}

fn timeline_element_edit_command_contracts_into_core(
    command: cont::TemplateTimelineElementEditCommand,
) -> core::EditCommandForTemplateTimelineElement {
    type C = cont::TemplateTimelineElementEditCommand;
    type Core = core::EditCommandForTemplateTimelineElement;

    match command {
        C::SetName { name } => Core::SetName(name),
        C::SetNote { note } => Core::SetNote(note),
        C::DeleteNote => Core::DeleteNote,
        C::SegmentDuration {
            duration_sec: duration,
        } => Core::SegmentDuration(*duration),
        C::BufferDuration {
            duration_sec: duration,
        } => Core::BufferDuration(*duration),
    }
}
