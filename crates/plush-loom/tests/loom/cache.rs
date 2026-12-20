use std::sync::Arc;

use plush_loom::{Bake, BakeCache, bake};

use crate::{Result, dressed, plush, pose};

fn coarse() -> Bake {
    Bake {
        cell: 0.2,
        ..Bake::default()
    }
}

#[test]
fn shares_the_full_bake_across_labels_view_and_squash() -> Result {
    let figure = Arc::new(plush()?);
    let mut cache = BakeCache::new(Arc::clone(&figure), coarse(), 2);
    let mut stand = pose("stand")?;
    let first = cache.get_or_bake(&stand)?;
    assert!(
        first
            .iter()
            .any(|part| part.material == "skin" && !part.mesh.index.is_empty())
    );
    stand.label = "another label".into();
    stand.view += 45.0;
    stand.squash = 0.2;
    let repeated = cache.get_or_bake(&stand)?;
    assert!(Arc::ptr_eq(&first, &repeated));
    let uncached = bake(&figure, &[stand], &coarse())?;
    assert_eq!(uncached.first().map(Vec::as_slice), Some(&*first));
    Ok(())
}

#[test]
fn a_hit_refreshes_recency_and_same_label_does_not_hide_new_poses() -> Result {
    let mut cache = BakeCache::new(plush()?, coarse(), 2);
    let stand = pose("stand")?;
    let mut wave = pose("wave")?;
    wave.label.clone_from(&stand.label);
    let a = cache.get_or_bake(&stand)?;
    let b = cache.get_or_bake(&wave)?;
    assert_ne!(a, b);
    assert!(Arc::ptr_eq(&a, &cache.get_or_bake(&stand)?));
    let mut blink = stand.clone();
    blink.eyes = "shut".into();
    let c = cache.get_or_bake(&blink)?;
    assert!(!Arc::ptr_eq(&a, &c));
    assert!(Arc::ptr_eq(&a, &cache.get_or_bake(&stand)?));
    let fresh = cache.get_or_bake(&wave)?;
    assert!(!Arc::ptr_eq(&b, &fresh));
    assert_eq!(b, fresh);
    Ok(())
}

#[test]
fn figure_detail_and_channels_are_isolated_and_match_uncached_results() -> Result {
    let plain = Arc::new(plush()?);
    let clothed = Arc::new(dressed()?);
    let stand = pose("stand")?;
    let mut detailed = coarse();
    detailed.fine.insert("skin".into(), 0.15);
    let mut rescaled = coarse();
    rescaled.channels.floats.insert("head_scale".into(), 0.75);
    let mut base = BakeCache::new(Arc::clone(&plain), coarse(), 1);
    let original = base.get_or_bake(&stand)?;
    for (figure, settings) in [
        (clothed, coarse()),
        (Arc::clone(&plain), detailed),
        (plain, rescaled),
    ] {
        let uncached = bake(&figure, std::slice::from_ref(&stand), &settings)?;
        let mut cache = BakeCache::new(figure, settings, 1);
        let meshes = cache.get_or_bake(&stand)?;
        assert_ne!(original, meshes);
        assert_eq!(uncached.first().map(Vec::as_slice), Some(&*meshes));
        assert!(Arc::ptr_eq(&meshes, &cache.get_or_bake(&stand)?));
    }
    assert!(Arc::ptr_eq(&original, &base.get_or_bake(&stand)?));
    Ok(())
}

#[test]
fn clearing_and_zero_capacity_release_only_the_cache_references() -> Result {
    let stand = pose("stand")?;
    for capacity in [0, 1] {
        let mut cache = BakeCache::new(plush()?, coarse(), capacity);
        let first = cache.get_or_bake(&stand)?;
        assert_eq!(Arc::strong_count(&first), capacity + 1);
        if capacity != 0 {
            cache.clear();
        }
        assert_eq!(Arc::strong_count(&first), 1);
        let second = cache.get_or_bake(&stand)?;
        assert!(!Arc::ptr_eq(&first, &second));
        assert_eq!(first, second);
    }
    Ok(())
}

#[test]
fn failed_bakes_propagate_and_leave_valid_entries_in_place() -> Result {
    let figure = Arc::new(plush()?);
    let mut cache = BakeCache::new(Arc::clone(&figure), coarse(), 1);
    let stand = pose("stand")?;
    let first = cache.get_or_bake(&stand)?;
    let mut invalid = stand.clone();
    invalid.y = f32::MAX;
    let expected = bake(&figure, std::slice::from_ref(&invalid), &coarse()).err();
    assert!(expected.is_some());
    for _ in 0..2 {
        assert_eq!(cache.get_or_bake(&invalid).err(), expected);
        assert!(Arc::ptr_eq(&first, &cache.get_or_bake(&stand)?));
    }
    Ok(())
}
