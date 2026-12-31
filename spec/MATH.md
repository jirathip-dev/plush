# Maths reference: units, gait and walk

The mathematical contract for the Rust core (`plushspec`) and every host that moves a figure. The skeleton and its poses
are in `BODY.md`. Any formula change updates its fixtures: `gait-conformance-v1.json` for §2 and
`walk-conformance-v2.json` for §2.1. The core's conformance tests match every fixture to `<= 1e-5`; for the leg IK degree
fields, `walk-conformance-v2.json` uses a fixed `ik_angle_tolerance` (degrees).
Some fixtures hold generic points worked out from this text and `BODY.md`, never by the core, so a wrong sign, term or
branch in the core shows: the `generic_*` gaits, `rig-kernel-conformance-v1.json` (`BODY.md` §1) and
`walk-kernel-conformance-v2.json` (§2.1; its `tolerance` is 5e-5, as a hundred `f32` steps add up).

---

## 1. Coordinate System & Units

- **Units:** Metres (`1.0` = 1 metre; standard bipedal plush height ~`1.55 m` in diorama space, scaled by consumer).
- **Axes:** Right-handed, **+Y up**, **+X right**, **+Z forward** (character faces `+Z` at `facing_yaw = 0`).

---

## 2. Procedural Gait

The skeleton, its frames and joint points are defined in `BODY.md` §1. The gait drives a walk cycle on top of a pose.

Given per-plush `gait` parameters, cycle `phase` (radians), and normalized `speed` (`s = clamp(speed, 0.0, 1.0)`):
```
sin_p           = sin(phase)
cos_p           = cos(phase)
hop_wave        = abs(sin(phase))
foot_l_z        = stride_length * sin_p * s
foot_r_z        = -foot_l_z
foot_l_y        = step_height * max(0.0, cos_p) * s
foot_r_y        = step_height * max(0.0, -cos_p) * s
pelvis_y_offset = (body_bob * (1.0 - hop_bias) * abs(sin_p) + body_bob * hop_bias * hop_wave * hop_wave) * s
torso_roll      = 0.085 * sin_p * s
arm_l_swing     = -arm_swing * sin_p * s
arm_r_swing     = arm_swing * sin_p * s
ear_bounce      = ear_bounce * sin(phase * 2.0 - 0.45) * s
tail_yaw        = tail_sway * cos_p * s
```

### 2.1 The walk and the ground (`plushspec::walk`)

A `Walker` stands at `at = (x, z)` facing `heading` (radians about +Y, `forward = (sin heading, cos heading)`),
with a gait `phase` that starts at `0` and a speed `s` in `0…1` that starts at `0`. The host answers
`Ground::at(x, z)`: the ground's height there and its rise along X and along Z. `wrap` brings an angle into
`[-π, π)`; `side` is `-1` for `L`, `+1` for `R`; `rot(h)(x, z) = (x·cos h + z·sin h, -x·sin h + z·cos h)`.
Each `step(dt, walk, ground)`:

1. **Towards the spot.** With a spot `t` farther than `0.03` m:
   ```
   d       = |t - at|
   way     = atan2(t.x - at.x, t.z - at.z)
   heading = wrap(heading + clamp(wrap(way - heading), -π·dt, π·dt))
   want    = max(0, cos(wrap(way - heading))) * min(1, d / (pace * 0.25))
   s       = s + clamp(want - s, -dt / 0.25, dt / 0.25)
   moved   = min(s * pace * dt, d)
   at      = at + forward * moved
   phase   = (phase + moved * rate) mod 2π
   ```
   `rate` is `k = 2π / (4 * stride_length)`, one cycle every four strides, but a foot that landed short of a full stride
   is left sooner, so that it is one stride behind its spot, not more, when the other foot lands:
   ```
   n     = floor((phase - π/2) / π)                      (before the step; L stands for n = 0, else R)
   left  = π/2 + (n + 1)·π - phase                       (the phase left until the foot in the air lands)
   room  = stride_length + lead.S                        (S the foot that stands; lead.S is step 6's)
   rate  = clamp(left / room, k, 2k),   2k when room <= 0
   ```
   With no stride, `rate = 0`; with `Feet::AsPosed`, `rate = k`.
2. **Standing** (no spot, or within `0.03` m, `arrived`): while `s > 0`, `s = max(s - dt / 0.25, 0.25)` and the
   phase runs on by `s * pace * dt * 2π / (4 * stride_length)` until it reaches the next landing
   `π/2 + k·π`; there it stops and `s = 0`. A figure as posed, and one on its first step up from that, has no step
   to finish: `s = 0` at once, and the phase goes back to the landing it had last, `π/2 + n·π` with step 1's `n`.
3. `g = gait(phase, s)` (above). A foot is lifted while `g.foot_S_y > 0`, else planted.
4. **Spots.** A foot's rest offset is `rest.S = (side * hip_joint.x + knee.x + ankle.x, hip_joint.z + knee.z + ankle.z)`,
   its spot `spot.S(ahead) = at + rot(heading)(rest.S + (0, ahead))`. `Walker::new` plants each foot on `spot.S(0)`.
5. **A lifted foot** asks the ground at `land = spot.S(stride_length * s)`. On lifting it keeps its point as
   `from` and its swing progress as `u0`; the progress is `u.L = (sin phase + 1) / 2`, `u.R = (1 - sin phase) / 2`,
   the share travelled `v = clamp((u - u0) / (1 - u0), 0, 1)`. Its line point is `line = from + (land - from) * v`
   (`land` at the height asked), and the foot is at `line + (0, g.foot_S_y, 0)`. A foot that has not
   stood on the ground yet has no height to keep: its `from` takes `land`'s height and slope back to its own point,
   `height + slope · (foot.xz - land)`.
6. **A planted foot** that plants lands on `land`, or keeps its line point when its swing stopped part way
   (`s = 0`). `lead.S` is then how far it stands ahead of its spot, `forward · (foot.xz - spot.S(0))`, and each later
   step takes its `moved` off: where the foot would be, from its spot, had the body not turned. `Walker::new` starts it
   at `0`. The foot holds its `(x, z)` until the body turns away and leaves it behind: one farther than `slack` from
   `spot.S(0)` is drawn along, and so is one out of its leg's `reach` (step 8's) from the hip joint, or farther to a side
   of it than `spread`: a leg stretched to its `reach` gets no farther aside, as its joints are not in one line (`P` is
   step 8's). It asks the ground at the point it ends on and stands at the height given.
   ```
   slack   = 0.1 * stride_length + clamp(|lead.S|, stride_length, 2 * stride_length)
   hip.S   = at + rot(heading)(side * hip_joint.x, hip_joint.z)
   foot.xz = aside(within(hip.S, reach, within(spot.S(0), slack, foot.xz)))
   within(c, r, p) = c + (p - c) * r / |p - c|  when |p - c| > r, else p
   spread  = hypot(P.x, P.y)  for |D| = reach
   aside(p) = hip.S + rot(heading)(clamp(q.x, -spread, spread), q.z)  where q = rot(-heading)(p - hip.S)
   ```
   A walk that does not turn never leaves a foot more than `|lead.S|` from its spot, so the slack draws none, whatever
   the stride, the pace or the stops on the way; only a stride too long for the leg's reach does.
7. **The pose.** The caller's pose with `y += pelvis_y_offset`, `roll += torso_roll`, `armL[0] += arm_l_swing`,
   `armR[0] += arm_r_swing`, `tail += tail_yaw` (radians to degrees); `ears = ear_bounce`.
8. **The legs**, in the walk frame (origin at `(at.x, base - down, at.z)`, `+Z` forward), where `base` is the sum of the
   mean of the two feet's ground (a lifted foot's is its line's height) and `lag`, `top` the highest of `base` and the two,
   `rest_height = hip_joint.y + knee.y + ankle.y` and `reach = |knee + ankle|`:
   ```
   H.S    = (side * hip_joint.x, pose.y + hip_joint.y, hip_joint.z)
   A.S    = (rot(-heading)(foot.xz - at), foot.y + rest_height - base + down)
   room.S = sqrt(max(reach² - across², 0)) - (H.y - A0.y)
   drop   = max(0, max over planted feet of -room.S)
   down   = drop, or -rise when drop = 0
   D      = A.S - H.S
   C      = knee.y * ankle.y + knee.z * ankle.z,   S = knee.z * ankle.y - knee.y * ankle.z
   kneeS  = max(0, atan2(S, C) + acos(clamp(((|D|² - |knee|² - |ankle|²) / 2 - knee.x * ankle.x) / hypot(C, S), -1, 1)))
   P      = knee + rx(kneeS) · ankle
   legS.1 = whichever of wrap(±acos(clamp(D.x / hypot(P.x, P.y), -1, 1)) - atan2(P.y, P.x)) is nearer 0
   legS.0 = wrap(atan2(D.z, D.y) - atan2(P.z, sin(legS.1) * P.x + cos(legS.1) * P.y))
   E.S    = rx(legS.0) · rz(legS.1) · P                 (the ankle the angles give, from the hip)
   ankleS = clamp(-atan(slope.x * sin heading + slope.z * cos heading), -30°, 30°)
   ```
   `A0` is `A` with `down = 0`, `across` the horizontal distance from `H` to `A`, and `slope` the answer asked for
   that foot. A leg reaches its aim `D` when `|E - D| < 1e-5`. A lifted foot out of reach does not bring the hips down:
   its leg stretches towards it.

   `rise` is for a crouch lower than a leg can fold: it lifts the hips until every planted foot can have its spot.
   ```
   least   = hypot(|knee + rx(atan2(S, C) + π) · ankle|, 0.01)     (the leg folded all the way, with a little to spare)
   fold(a) = sqrt(max(least² - a², 0))
   rise    = max(0, max of fold(across.S) - (H.y - A0.y) over the planted feet with A0.y - H.y <= fold(across.S))
   ```
   `lag` is for a figure that gets up: its hips start at the height they had as posed, not over the feet's mean. It is `0`
   for `Walker::new`. On the first step after one with `Feet::AsPosed` it is that step's figure height less the mean of the
   two feet's ground and less `pelvis_y_offset`, and each later step brings it nearer to `0` by up to `0.5 * dt`.
9. **Out of the ground.** A lifted foot's line cuts the corner of a step, and hips brought down over one foot can
   leave the other leg no way to its own spot. For each foot but a planted one whose leg reaches its aim, where `to` is
   `land` with its height for a lifted foot, and `from` and `to` are both the foot for a planted one:
   ```
   Q.S        = at + rot(heading)((H.S + E.S).xz)
   plane.S(q) = to.S.y + slope.S · (q - to.S.xz)
   uneven(h)  = |h - plane.F(Q.S)| > 1e-4 or |from.F.y - plane.F(from.F.xz)| > 1e-4,   for either foot F
   floor.S    = the ground asked at Q.S
   under.S    = floor.S + rest_height - (base - down + H.y + E.y)
   most.S     = max(drop, max(top, floor.S) - (base - down))
   want.S     = under.S when uneven(floor.S), else under.S - most.S
   bend.S     = 0 when want.S <= 0, want.S when the leg reaches the aim E.S + (0, want.S, 0), else where `low` ends after
                12 halvings of low…high = 0…want.S: the middle becomes `low` when the leg reaches the aim that much over
                E.S, `high` when it does not; one of at most 1e-4 is 0. The leg takes the angles for E.S + (0, bend.S, 0)
   raise      = the largest of under.S - bend.S, and of 0 when a planted leg reaches its aim
   ```
   So a leg bends to lift its foot over a step, straight up from where it is, and the foot that stands stays where it
   stands. Only when the knee is folded as far as it goes does the figure rise by what is left. On ground that every
   answer puts in one plane there is no step: the figure gives back as much of `drop` as brings the ankle out of the
   ground, and a leg bends only for what is over that. No foot is left under the ground. A figure stands above `base` on a
   level floor only in a crouch too low for its legs. When no planted leg reaches its aim, `raise` may be less than 0 and
   brings the figure down to the ground.
10. **The placement.** `world = t(at.x, base - down + raise, at.z) · ry(heading - pose.view)`, so the figure faces its
   heading whatever the pose's `view`; `squash = pose.squash`. With `Feet::AsPosed` the figure stands at the height `y0`
   of the ground under `at`, and the pose is returned as given. Its feet are planted where they can stay when it gets up,
   with `rest` that of a foot at `side = 0`:
   ```
   low(h)  = y0 + pose.y + hip_joint.y - rest_height - h < fold(hypot(rest.x, rest.z - hip_joint.z))
   out.S   = ±fold(rest.x) - (rest.z - hip_joint.z)         (+ for the foot that stands, step 1's S, - for the other)
   lead.S  = out.S when low(y0 + slope · (spot.S(0) - at)), else 0
   foot.y  = the ground asked at spot.S(lead.S)
   lead.S  = out.S when low(foot.y) and lead.S = 0
   foot.xz = spot.S(lead.S)
   ```
   A foot stays on its spot when the leg can fold to it. A lower figure has one foot ahead of its hips and the one that
   lifts next behind, each as far as the folded leg is long, so it gets up with both feet on the ground and in place.

The ground is asked at most four times a step (once a foot and once more under each ankle that is lifted or off its spot; as
posed, once under the figure and once a foot) and no answer is kept for the next step. No random number is drawn. `walk-conformance-v2.json` holds the neutral figure walked
over a level floor, a ramp and a kerb, straight and through a sharp turn, every tenth step's stance, to `1e-5` (except the leg IK degree
fields `legL`, `legR`, `kneeL`, `kneeR`, where `acos` at full reach and small `hypot(P.x, P.y)` magnifies
1-ulp platform `libm` differences when converted to degrees; those use a fixed `ik_angle_tolerance` of `5e-3`
degrees, unscaled by angle magnitude).
