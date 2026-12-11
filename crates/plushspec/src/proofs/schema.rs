use crate::types::{PlushPrimitive, PlushSpecError, PrimitiveKind};

fn any_kind() -> PrimitiveKind {
    let k: u8 = kani::any();
    kani::assume(k < 6);
    match k {
        0 => PrimitiveKind::Sphere,
        1 => PrimitiveKind::Ellipsoid,
        2 => PrimitiveKind::RoundBox,
        3 => PrimitiveKind::Capsule,
        4 => PrimitiveKind::RoundCone,
        _ => PrimitiveKind::Cylinder,
    }
}

fn bit(mask: u16, idx: u16) -> bool {
    (mask & (1 << idx)) != 0
}

fn missing_matches(field: &str, mask: u16) -> bool {
    match field {
        "center" => !bit(mask, 0),
        "radii" => !bit(mask, 1),
        "half_extents" => !bit(mask, 2),
        "a" => !bit(mask, 3),
        "b" => !bit(mask, 4),
        "r" => !bit(mask, 5),
        "r1" => !bit(mask, 6),
        "r2" => !bit(mask, 7),
        "h" => !bit(mask, 8),
        _ => false,
    }
}

#[kani::proof]
#[kani::unwind(16)]
fn primitive_validate_completeness() {
    let kind = any_kind();
    let mask: u16 = kani::any();
    kani::assume(mask < 512);

    let prim = PlushPrimitive {
        id: String::new(),
        kind,
        center: bit(mask, 0).then_some([0.0; 3]),
        radii: bit(mask, 1).then_some([1.0; 3]),
        half_extents: bit(mask, 2).then_some([1.0; 3]),
        a: bit(mask, 3).then_some([0.0; 3]),
        b: bit(mask, 4).then_some([0.0, 1.0, 0.0]),
        r: bit(mask, 5).then_some(0.5),
        r1: bit(mask, 6).then_some(0.2),
        r2: bit(mask, 7).then_some(0.1),
        h: bit(mask, 8).then_some(0.5),
        smin_k: 0.0,
        material: String::new(),
    };

    let expected_ok = match kind {
        PrimitiveKind::Sphere => bit(mask, 0) && bit(mask, 5),
        PrimitiveKind::Ellipsoid => bit(mask, 0) && bit(mask, 1),
        PrimitiveKind::RoundBox => bit(mask, 0) && bit(mask, 2) && bit(mask, 5),
        PrimitiveKind::Capsule => bit(mask, 3) && bit(mask, 4) && bit(mask, 5),
        PrimitiveKind::RoundCone => bit(mask, 3) && bit(mask, 4) && bit(mask, 6) && bit(mask, 7),
        PrimitiveKind::Cylinder => bit(mask, 0) && bit(mask, 5) && bit(mask, 8),
    };

    let ok = match prim.validate() {
        Ok(()) => expected_ok,
        Err(PlushSpecError::MissingPrimitiveField { field, .. }) => {
            !expected_ok && missing_matches(field, mask)
        }
        Err(_) => false,
    };
    assert!(ok);
}
