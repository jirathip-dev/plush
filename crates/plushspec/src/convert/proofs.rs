use super::{
    OLDEST_CONVERTED, OLDEST_SCENE_CONVERTED, OUTFIT_STEPS, PLUSH_STEPS, SCENE_SCHEMA_VERSION,
    SCENE_STEPS, SUPPORTED_SCHEMA_VERSION, Step, pending,
};

fn chain_is_total(steps: &[Step], oldest: u32, current: u32) -> bool {
    let from: u32 = kani::any();
    match pending(from, oldest, steps) {
        Some(rest) => {
            from >= oldest
                && from <= current
                && u32::try_from(rest.len()).is_ok_and(|left| left == current - from)
        }
        None => from < oldest || from > current,
    }
}

#[kani::proof]
#[kani::unwind(4)]
fn schema_steps_chain_to_the_current_version() {
    assert!(
        chain_is_total(&PLUSH_STEPS, OLDEST_CONVERTED, SUPPORTED_SCHEMA_VERSION)
            && chain_is_total(&OUTFIT_STEPS, OLDEST_CONVERTED, SUPPORTED_SCHEMA_VERSION)
            && chain_is_total(&SCENE_STEPS, OLDEST_SCENE_CONVERTED, SCENE_SCHEMA_VERSION)
    );
}
