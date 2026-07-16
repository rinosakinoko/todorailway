use super::*;
fn push_and_return_elem(train_path: &mut DraftTrainPath, name: &str) -> DraftTimelineElement {
    train_path.push_timeline_element();
    let elem = train_path.timeline_elements_mut().last().unwrap();
    elem.set_name(name.to_string());
    elem.clone()
}

#[test]
fn insert_timeline_element_works() {
    // given
    let mut train_path = DraftTrainPath::default();
    push_and_return_elem(&mut train_path, "Element 1");
    push_and_return_elem(&mut train_path, "Element 2");

    // when
    let result = train_path.insert_timeline_element(1);

    // then
    assert!(result.is_ok());
    assert!(train_path
        .timeline_elements()
        .nth(1)
        .unwrap()
        .name()
        .is_none());
}

#[test]
fn cannot_insert_timeline_element_out_of_range() {
    // given
    let mut train_path = DraftTrainPath::default();
    push_and_return_elem(&mut train_path, "Element 1");
    push_and_return_elem(&mut train_path, "Element 2");

    // when
    let result = train_path.insert_timeline_element(3);

    // then
    assert!(result.is_err());
}

#[test]
fn remove_timeline_element_works() {
    // given
    let mut train_path = DraftTrainPath::default();
    let _elem_1 = push_and_return_elem(&mut train_path, "Element 1");
    let elem_2 = push_and_return_elem(&mut train_path, "Element 2");
    let elem_3 = push_and_return_elem(&mut train_path, "Element 3");

    // when
    let result = train_path.remove_timeline_element(0);

    // then
    assert!(result.is_ok());
    let expected = [elem_2, elem_3];
    train_path
        .timeline_elements()
        .zip(expected.iter())
        .for_each(|(found, expected)| {
            assert_eq!(found, expected);
        });
}

#[test]
fn cannot_remove_timeline_element_out_of_range() {
    // given
    let mut train_path = DraftTrainPath::default();
    let elem_1 = push_and_return_elem(&mut train_path, "Element 1");
    let elem_2 = push_and_return_elem(&mut train_path, "Element 2");
    let elem_3 = push_and_return_elem(&mut train_path, "Element 3");

    // when
    let result = train_path.remove_timeline_element(3);

    // then
    assert!(result.is_err());

    let expected = [elem_1, elem_2, elem_3];
    train_path
        .timeline_elements()
        .zip(expected.iter())
        .for_each(|(found, expected)| {
            assert_eq!(found, expected);
        });
}

#[test]
fn reorder_backward_timeline_element_works() {
    // given
    let mut train_path = DraftTrainPath::default();
    let elem_1 = push_and_return_elem(&mut train_path, "Element 1");
    let elem_2 = push_and_return_elem(&mut train_path, "Element 2");
    let elem_3 = push_and_return_elem(&mut train_path, "Element 3");
    let elem_4 = push_and_return_elem(&mut train_path, "Element 4");

    // when
    let result = train_path.reorder_timeline_element(0, 2);

    // then
    assert!(result.is_ok());
    let expected = [elem_2, elem_3, elem_1, elem_4];
    train_path
        .timeline_elements()
        .zip(expected.iter())
        .for_each(|(found, expected)| {
            assert_eq!(found, expected);
        });
}

#[test]
fn reorder_forward_timeline_element_works() {
    // given
    let mut train_path = DraftTrainPath::default();
    let elem_1 = push_and_return_elem(&mut train_path, "Element 1");
    let elem_2 = push_and_return_elem(&mut train_path, "Element 2");
    let elem_3 = push_and_return_elem(&mut train_path, "Element 3");
    let elem_4 = push_and_return_elem(&mut train_path, "Element 4");

    // when
    let result = train_path.reorder_timeline_element(2, 0);

    // then
    assert!(result.is_ok());
    let expected = [elem_3, elem_1, elem_2, elem_4];
    train_path
        .timeline_elements()
        .zip(expected.iter())
        .for_each(|(found, expected)| {
            assert_eq!(found, expected);
        });
}

#[test]
fn cannot_reorder_timeline_element_out_of_range() {
    // given
    let mut train_path = DraftTrainPath::default();
    let elem_1 = push_and_return_elem(&mut train_path, "Element 1");
    let elem_2 = push_and_return_elem(&mut train_path, "Element 2");
    let elem_3 = push_and_return_elem(&mut train_path, "Element 3");

    // when
    let result = train_path.reorder_timeline_element(0, 3);

    // then
    assert!(result.is_err());

    let expected = [elem_1, elem_2, elem_3];
    train_path
        .timeline_elements()
        .zip(expected.iter())
        .for_each(|(found, expected)| {
            assert_eq!(found, expected);
        });
}
