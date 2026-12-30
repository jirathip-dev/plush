use super::*;
use crate::pattern::Form;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

fn body() -> Field {
    let own = |bone, x: f32| {
        let size = Vec3::splat(4.0);
        let piece = Piece::new(bone, Vec3::X * x, Form::Ball(size));
        let piece = Piece {
            pair: bone.paired(),
            ..piece
        };
        Solid::new(piece, placed(&piece))
    };
    let solids = vec![own(Bone::Hips, 0.0), own(Bone::Arm, 9.0)];
    let on = |bone| (bone, Mat4::from_translation(Vec3::new(0.2, 0.1, 0.0)));
    Field {
        parts: parts(&solids),
        solids: Solids::new(solids),
        frames: Bone::ALL.map(on).to_vec(),
        unit: 2.0,
    }
}

#[test]
fn a_blob_is_mirrored_only_off_the_middle_or_on_a_paired_bone() {
    let body = body();
    let at = |bone, x: f32| Area::Blob {
        bone,
        at: Vec3::X * x,
        size: Vec3::splat(0.2),
    };
    let on = |bone, x: f32, p: f32| body.area(&at(bone, x), Vec3::new(p, 0.1, 0.0));
    assert!(close(on(Bone::Hips, 0.3, 0.5), -0.1));
    assert!(close(on(Bone::Hips, 0.3, -0.5), -0.1));
    assert!(close(on(Bone::Hips, -0.7, -0.5), -0.1));
    assert!(close(on(Bone::Hips, -0.7, 0.5), 0.9));
    assert!(close(on(Bone::Arm, -0.3, -8.0), 8.0));
    assert!(close(on(Bone::Hips, 1e-4, -0.2), 0.3001));
    let flat = Area::Blob {
        bone: Bone::Hips,
        at: Vec3::ZERO,
        size: Vec3::ZERO,
    };
    assert!(close(body.area(&flat, Vec3::new(0.2, 0.1, 0.0)), -1e-3));
}

#[test]
fn an_area_stops_where_its_bone_does() {
    let body = body();
    let wide = Area::Blob {
        bone: Bone::Hips,
        at: Vec3::ZERO,
        size: Vec3::splat(40.0),
    };
    let seam = |x: f32| x.abs() - 2.0 - ((x.abs() - 9.0).abs() - 2.0);
    for x in [1.0, 4.0, 5.0, 8.0] {
        let p = Vec3::X * x;
        assert!(close(body.area(&Area::Bone(Bone::Hips), p), seam(x)));
        assert!(close(body.area(&Area::Bone(Bone::Arm), p), -seam(x)));
        assert!(close(body.area(&wide, p), seam(x)));
        for area in [
            stripes(Bone::Hips, Vec3::Y, 0.1, 1.0),
            spots(Bone::Hips, 0.1, 1.0),
        ] {
            let own = body.area(&area, p);
            assert!(own >= seam(x) - 1e-5 && own <= seam(x).max(0.2), "{own}");
        }
    }
}

fn stripes(bone: Bone, along: Vec3, gap: f32, share: f32) -> Area {
    Area::Stripes {
        bone,
        along,
        gap,
        share,
    }
}

fn spots(bone: Bone, gap: f32, share: f32) -> Area {
    Area::Spots { bone, gap, share }
}

#[test]
fn stripes_come_once_a_gap_as_wide_as_their_share_and_waver_a_little() {
    let body = body();
    for (gap, share) in [(0.3, 0.4), (0.2, 0.25)] {
        for y in (0..80_u16).map(|i| f32::from(i) * 0.01 - 0.4) {
            let p = Vec3::new(0.3, y, 0.05);
            let q = p - Vec3::new(0.2, 0.1, 0.0);
            let bend = (noise(q * 4.5) - 0.5) * 0.35;
            let turns = q.y / gap + bend;
            let wanted = (0.5 - (turns.rem_euclid(1.0) - 0.5).abs()) * gap - share * gap * 0.5;
            let own = body.area(&stripes(Bone::Hips, Vec3::Y * 3.0, gap, share), p);
            assert!(close(own, wanted), "{y}: {own} {wanted}");
            let up = body.area(&stripes(Bone::Hips, Vec3::ZERO, gap, share), p);
            assert!(close(up, wanted), "a stripe along nothing runs up");
        }
    }
    let all = stripes(Bone::Hips, Vec3::Y, 0.3, 7.0);
    let none = stripes(Bone::Hips, Vec3::Y, 0.3, -7.0);
    for i in 0..30 {
        let p = Vec3::Y * float(i) * 0.02;
        assert!(body.area(&all, p) < 1e-6 && body.area(&none, p) >= 0.0);
    }
}

#[test]
fn a_spot_is_near_every_place_and_each_lies_in_its_own_cell() {
    let body = body();
    let area = |share| spots(Bone::Hips, 0.4, share);
    for i in 0..60 {
        let p = Vec3::new(float(i % 7), float(i % 5), float(i % 11)) * 0.09;
        let q = (p - Vec3::new(0.2, 0.1, 0.0)) / 0.4;
        let far = nearest_spot(q);
        assert!(close(spot(q), far), "{q}: {} {far}", spot(q));
        assert!(close(body.area(&area(0.3), p), (far - 0.15) * 0.4));
        assert!(close(body.area(&area(3.0), p), (far - 0.5) * 0.4));
        assert!(close(body.area(&area(-3.0), p), far * 0.4));
    }
}

fn nearest_spot(q: Vec3) -> f32 {
    let mut near = f32::MAX;
    let base = q.floor();
    for x in [-1.0, 0.0, 1.0] {
        for y in [-1.0, 0.0, 1.0] {
            for z in [-1.0, 0.0, 1.0] {
                let cell = base + Vec3::new(x, y, z);
                let by = |salt: f32| noise((cell + Vec3::splat(salt)) * 7.0);
                let middle = cell + Vec3::new(by(0.3), by(11.3), by(23.3));
                near = near.min(q.distance(middle) * by(31.3).mul_add(0.6, 0.8));
            }
        }
    }
    near
}

#[test]
fn areas_are_joined_and_cut_by_one_another() {
    let body = body();
    let [head, arm] = [Bone::Hips, Bone::Arm].map(|bone| Box::new(Area::Bone(bone)));
    for x in [1.0, 4.4, 4.6, 7.0] {
        let p = Vec3::X * x;
        let [a, b] = [&head, &arm].map(|area| body.area(area, p));
        assert!(close(
            body.area(&Area::Both(head.clone(), arm.clone()), p),
            a.max(b)
        ));
        assert!(close(
            body.area(&Area::Less(head.clone(), arm.clone()), p),
            a.max(-b)
        ));
        assert!(close(
            body.area(&Area::Less(arm.clone(), head.clone()), p),
            b.max(-a)
        ));
    }
}
