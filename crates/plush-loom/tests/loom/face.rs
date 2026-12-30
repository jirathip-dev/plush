use plush_loom::{Control, Expression, Face};

use crate::articulation::EXPRESSIONS;

#[test]
fn a_face_at_rest_moves_nothing_and_a_set_face_names_what_it_moves() {
    assert_eq!(Face::default().moved().count(), 0);
    assert_eq!(Expression::Neutral.face(), Face::default());
    for expression in EXPRESSIONS.into_iter().skip(1) {
        assert!(expression.face().moved().count() > 1, "{expression:?}");
    }
    let sad: Vec<Control> = Expression::Sad.face().moved().collect();
    let all = [Control::Wide, Control::Raise, Control::Knit, Control::Smile];
    assert_eq!(sad, all);
}
