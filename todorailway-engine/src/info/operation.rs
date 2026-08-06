use todorailway_contracts::{
    DispatchSessionInfo, EditSessionInfo, OperationCommandCandidate, OperationInfo, SessionInfo,
};

pub(crate) fn operation_info_with_dispatch_session(
    dispatch_session_info: DispatchSessionInfo,
) -> OperationInfo {
    OperationInfo {
        session_info: SessionInfo::Dispatch {
            details: dispatch_session_info,
        },
        available_commands: vec![],
    }
}

pub(crate) fn operation_info_with_edit_session(
    edit_session_info: EditSessionInfo,
) -> OperationInfo {
    OperationInfo {
        session_info: SessionInfo::Edit {
            details: edit_session_info,
        },
        available_commands: vec![],
    }
}

pub(crate) fn operation_info_with_no_session() -> OperationInfo {
    type C = OperationCommandCandidate;
    OperationInfo {
        session_info: SessionInfo::NotInitialized,
        available_commands: vec![C::InitDispatchSessionNextAvailable],
    }
}
