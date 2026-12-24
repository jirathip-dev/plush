# PlushSpec Maths & Lighting Reference (Schema v3)

Canonical mathematical contract for the Rust core (`plushspec`) and every host that draws or samples a plush.
Recipes and outfits are schema v3: the body itself is written in the body language of `BODY.md`, which
uses the formulas below. Any formula change requires bumping `schema_version` and updating the fixtures
(`sdf-conformance-v1.json` for §2–4 and the gait, `walk-conformance-v2.json` for the walk, `body-conformance-v2.json` for the body language and
§7). The core's conformance tests must match every fixture to `<= 1e-5` (§7's noise
vectors: `noise_tolerance`).
For §5.1's leg IK degree fields, `walk-conformance-v2.json` uses a fixed `ik_angle_tolerance` (degrees).
Three more fixtures hold generic points worked out from this text and `BODY.md`, never by the core, so a wrong
sign, term or branch in the core shows: `kernel-conformance-v1.json` (every operator and function, §2–4, the gait
and §7), `rig-kernel-conformance-v1.json` (`BODY.md` §1) and `walk-kernel-conformance-v2.json` (§5.1; its
`tolerance` is 5e-5, as a hundred `f32` steps add up).

---

## 1. Coordinate System & Units

- **Units:** Metres (`1.0` = 1 metre; standard bipedal plush height ~`1.55 m` in diorama space, scaled by consumer).
- **Axes:** Right-handed, **+Y up**, **+X right**, **+Z forward** (character faces `+Z` at `facing_yaw = 0`).
- **2D Rotation (`rot2(v, a)`):**
  ```
  rot2((x, y), a) = (cos(a) * x - sin(a) * y, sin(a) * x + cos(a) * y)
  ```
- **Colors:** Stored in JSON as sRGB `[r, g, b]` in `0.0...1.0`. Converted to linear before lighting via `pow(c, 2.2)` and tone-mapped back to sRGB via ACES filmic + `pow(c, 1.0 / 2.2)`.

---

## 2. Smooth Union (`smin`, Polynomial k)

Given distances `a`, `b` and smoothing radius `k > 0`:
```
h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0)
smin(a, b, k) = mix(b, a, h) - k * h * (1.0 - h)
```
Where `mix(x, y, t) = x * (1.0 - t) + y * t`. If `k <= 0`, returns `min(a, b)`.

`k` is the blend width in metres: where `|a - b| >= k` the result is plain `min(a, b)`; closer than that the
surfaces fillet, and at `a = b` the result sits `k / 4` below `min(a, b)`. Each join (a primitive's `smin_k`,
or a body-language `smin` call) carries its own `k`.

## 2b. Reading Files: Versions and Unknown Keys

- **Version first.** A reader decodes only `schema_version` before anything else. Plush and outfit files are version `3`: a version `2` file is converted as it is read, one step a version on the JSON tree, before it is decoded (the steps hold version 2's defaults; the types hold none). A version above `3` or below `2` is refused as an unsupported version, whatever the rest of the file holds. Scene files must be version `1`. A negative or non-integer version is malformed JSON.
- **Plush and scene files are read leniently.** A reader ignores keys it does not know, so a newer writer can add optional fields without breaking older readers. The schemas say the same (`additionalProperties: true`). Required fields, vector lengths (3, or 2 for `pos_xz`) and each shape kind's required fields (§3) are still enforced.
- **Outfit files are read strictly.** Any key outside §6's list is refused, so a body field put in an outfit fails loudly (`outfit.schema.json` has `additionalProperties: false`).

---

## 3. Primitive Signed Distance Functions

`sphere`, `ellipsoid`, `roundBox`, and `cylinder` are evaluated in local point `p - center`.
`capsule` and `roundCone` use world-space endpoints `a` and `b` directly and ignore `center`.

### 3.1 `sphere` (required: `center`, `r`)
```
sdSphere(p, r) = length(p) - r
```

### 3.2 `ellipsoid` (required: `center`, `radii = (rx, ry, rz)`)
```
k0 = length(p / r)
k1 = length(p / (r * r))
sdEllipsoid(p, r) = k0 * (k0 - 1.0) / max(k1, 1e-5)
```

### 3.3 `roundBox` (required: `center`, `half_extents = (bx, by, bz)`, `r`)
```
q = abs(p) - b + r
sdRoundBox(p, b, r) = length(max(q, 0.0)) + min(max(q.x, max(q.y, q.z)), 0.0) - r
```

### 3.4 `capsule` (required: `a`, `b`, `r`)
```
pa = p - a
ba = b - a
h  = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0)
sdCapsule(p, a, b, r) = length(pa - ba * h) - r
```

### 3.5 `roundCone` (required: `a`, `b`, `r1`, `r2`)
```
ba  = b - a
l2  = dot(ba, ba)
rr  = r1 - r2
a2  = l2 - rr * rr
il2 = 1.0 / max(l2, 1e-5)
pa  = p - a
y   = dot(pa, ba)
z   = y - l2
d   = pa * l2 - ba * y
x2  = dot(d, d)
y2  = y * y * l2
z2  = z * z * l2
k   = sign(rr) * rr * rr * x2
if sign(z) * a2 * z2 > k:  return sqrt(x2 + z2) * il2 - r2
if sign(y) * a2 * y2 < k:  return sqrt(x2 + y2) * il2 - r1
return (sqrt(x2 * a2 * il2) + y * rr) * il2 - r1
```

### 3.6 `cylinder` (required: `center`, `r`, `h`)
```
d = abs(vec2(length(p.xz), p.y)) - vec2(r, h)
sdCylinder(p, r, h) = min(max(d.x, d.y), 0.0) + length(max(d, 0.0))
```

---

## 4. Plush Fleece Lighting Model

Inputs (all direction vectors normalized with `v / max(length(v), 1e-6)`; every reader uses exactly this `1e-6` guard; colors in **linear** RGB):
- `n`: surface normal
- `l`: key light direction (toward light)
- `v`: view direction (toward camera)
- `albedo`: linear base material color
- `keyCol`: linear key light color
- `ambCol`: linear ambient bounce color
- `rimCol`: linear velvet rim color
- `wrap`: wrap-diffuse softness (default `0.52` for plush fleece, `0.20` for hard props)
- `rimStrength`: velvet Fresnel strength (default `0.50` for plush fleece)
- `fuzz`: optional triplanar/sherpa fuzz modulation scalar in `0.0...1.0` (`wool = 0.93 + 0.12 * fuzz`)
- `ao`: ambient occlusion in `0.0...1.0`

Equations:
```
albedoFuzzed = albedo * (0.93 + 0.12 * fuzz)
diffKey      = clamp((dot(n, l) + wrap) / (1.0 + wrap), 0.0, 1.0)
hemi         = 0.68 + 0.32 * n.y
fresnel      = pow(1.0 - max(dot(n, v), 0.0), 2.5)
lit          = albedoFuzzed * (keyCol * diffKey + ambCol * hemi) * ao
             + mix(albedoFuzzed, rimCol, 0.50) * fresnel * rimStrength * ao
```

`dot(n, v)` of two normalized vectors is at most `1`; a reader holds it there, since rounding can pass `1` and `pow` of a
negative base is NaN.

ACES filmic tone map:
```
acesFilm(x) = clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0)
```

---

## 5. Skeleton & Procedural Gait

The skeleton, its frames and joint points are defined in `BODY.md` §1 (v2 replaces the v1 canonical
skeleton). The procedural gait below still drives a walk cycle on top of a pose.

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

### 5.1 The walk and the ground (`plushspec::walk`)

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
   `π/2 + k·π`; there it stops and `s = 0`.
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
   `spot.S(0)` is drawn along, and so is one out of its leg's `reach` (step 8's) from the hip joint. It asks the ground at
   the point it ends on and stands at the height given.
   ```
   slack   = 0.1 * stride_length + clamp(|lead.S|, stride_length, 2 * stride_length)
   hip.S   = at + rot(heading)(side * hip_joint.x, hip_joint.z)
   foot.xz = within(hip.S, reach, within(spot.S(0), slack, foot.xz))
   within(c, r, p) = c + (p - c) * r / |p - c|  when |p - c| > r, else p
   ```
   A walk that does not turn never leaves a foot more than `|lead.S|` from its spot, so the slack draws none, whatever
   the stride, the pace or the stops on the way; only a stride too long for the leg's reach does.
7. **The pose.** The caller's pose with `y += pelvis_y_offset`, `roll += torso_roll`, `armL[0] += arm_l_swing`,
   `armR[0] += arm_r_swing`, `tail += tail_yaw` (radians to degrees); `ears = ear_bounce`.
8. **The legs**, in the walk frame (origin at `(at.x, base - drop, at.z)`, `+Z` forward), where `base` is the
   mean of the two feet's ground (a lifted foot's is its line's height), `rest_height = hip_joint.y + knee.y + ankle.y`
   and `reach = |knee + ankle|`:
   ```
   H.S    = (side * hip_joint.x, pose.y + hip_joint.y, hip_joint.z)
   A.S    = (rot(-heading)(foot.xz - at), foot.y + rest_height - base + drop)
   drop   = max(0, max over planted feet of (H.y - A0.y - sqrt(max(reach² - across², 0))))
   D      = A.S - H.S
   C      = knee.y * ankle.y + knee.z * ankle.z,   S = knee.z * ankle.y - knee.y * ankle.z
   kneeS  = max(0, atan2(S, C) + acos(clamp(((|D|² - |knee|² - |ankle|²) / 2 - knee.x * ankle.x) / hypot(C, S), -1, 1)))
   P      = knee + rx(kneeS) · ankle
   legS.1 = whichever of wrap(±acos(clamp(D.x / hypot(P.x, P.y), -1, 1)) - atan2(P.y, P.x)) is nearer 0
   legS.0 = wrap(atan2(D.z, D.y) - atan2(P.z, sin(legS.1) * P.x + cos(legS.1) * P.y))
   ankleS = clamp(-atan(slope.x * sin heading + slope.z * cos heading), -30°, 30°)
   ```
   `A0` is `A` with `drop = 0`, `across` the horizontal distance from `H` to `A`, and `slope` the answer asked for
   that foot. A lifted foot out of reach does not bring the hips down: its leg stretches towards it.
9. **Out of the ground.** Hips brought down over one foot can leave the other leg no way to its own spot, and it
   ends off its aim. The figure then gives back as much of `drop` as brings that ankle out of the ground:
   ```
   E.S     = rx(legS.0) · rz(legS.1) · P                 (the ankle the angles give, from the hip)
   Q.S     = at + rot(heading)((H.S + E.S).xz)
   floor.S = the ground asked at Q.S for a lifted foot, foot.y + slope · (Q.S - foot.xz) for a planted one
   under.S = floor.S + rest_height - (base - drop + H.y + E.y)
   miss.S  = |E.y - D.y| + |(E.x - D.x, E.z - D.z)|
   raise   = max(0, min(drop, max over both feet of min(under.S, miss.S)))
   ```
   A leg that ends on its aim misses nothing and raises nothing, and the figure never stands above `base`.
10. **The placement.** `world = t(at.x, base - drop + raise, at.z) · ry(heading - pose.view)`, so the figure faces its
   heading whatever the pose's `view`; `squash = pose.squash`. With `Feet::AsPosed` the ground is asked once,
   under `at`, the figure stands at that height and the pose is returned as given. Its feet are planted on `spot.S(0)`
   with `lead.S = 0`, each at the height that answer gives there, `height + slope · (spot.S(0) - at)`.

The ground is asked at most three times a step (once a foot and once more under a lifted ankle, or once as posed) and no answer is
kept for the next step. No random number is drawn. `walk-conformance-v2.json` holds the neutral plush walked
over a level floor, a ramp and a kerb, straight and through a sharp turn, every tenth step's stance, to `1e-5` (except the leg IK degree
fields `legL`, `legR`, `kneeL`, `kneeR`, where `acos` at full reach and small `hypot(P.x, P.y)` magnifies
1-ulp platform `libm` differences when converted to degrees; those use a fixed `ik_angle_tolerance` of `5e-3`
degrees, unscaled by angle magnitude).

## 6. Outfits (`*.outfit.json`, schema `outfit.schema.json`)

An outfit adds wearable extras to any plush; the full merge is `BODY.md` §5.

- **What an outfit may set:** `body` additions (spaces, lets, parts by `layer`, materials, bound points and
  paint), `chalk` (0 to 1), `palette.shoe_upper`, `palette.shoe_sole`, `palette.shoe_accent`. Every one is
  optional.
- **What it may not set:** a body colour, a rig offset, proportions, gait, voice, or any other key. A reader
  refuses an outfit with any other key, so a recipe field put in an outfit fails loudly.
- **Merge rule (`wearing`):** start from the base plush and layer the outfit's body on top (`BODY.md` §5);
  each palette field the outfit sets replaces the base value. Applying an outfit is pure: the base plush
  is unchanged.
- **Looks in full (version 3):** an absent key never stands for a number or a colour the reader picks. A plush
  writes `palette.shoe_accent`, `gait.pace` (the walking speed, m/s), every space's and mark's `scale`, every
  part's `layer`, and a `base` setting all six surface fields for every material it lists; an outfit writes
  every space's `scale` and a full `base` for every material it lists. A file with one left out is refused,
  naming it. `chalk` on the plush is `0`; `voice.tts_voice` is an optional hint, the name of a voice in the
  host's speech engine, which plush never reads.
- **Materials:** an outfit's listed materials are its own. Wearing an outfit that lists a material the plush
  has is refused; an outfit may still set single `base` fields of a plush's material.
- **Fixture:** `fixtures/neutral-outfit.outfit.json` worn by `fixtures/neutral-plush.plush.json`; the
  dressed figure's samples are cases in `fixtures/body-conformance-v2.json`.

## 7. Body-Language Helpers

All maths is `f32`. `mix(x, y, t) = x + (y - x)·t`. `fract(x) = min(x - floor(x), 0.99999994)`.
`smoothstep(a, b, x)`: `t = clamp((x - a)/(b - a), 0, 1)`, `t·t·(3 - 2t)` (works with `a > b`).
`sign(0) = 0`. `normalize(v) = v / length(v)`. The body language's `smin(a, b, k)` is §2's formula with
this `mix` and without the `k <= 0` branch.

```
hash1(p)    = fract(q.x·q.y·q.z·(q.x + q.y + q.z)),
              q = 17 · fract(p·0.3183099 + 0.1)                 (0.3183099 is the f32 0x3ea2f984)
hash3(p)    = fract(sin(vec3(dot(p, (127.1, 311.7, 74.7)),
                             dot(p, (269.5, 183.3, 246.1)),
                             dot(p, (113.5, 271.9, 124.6)))) · 43758.5453)
vnoise(x)   = i = floor(x), f = fract(x), u = f·f·(3 - 2f);
              trilinear mix of hash1(i + (dx, dy, dz)), dx, dy, dz ∈ {0, 1}: mix over x by u.x,
              then over y by u.y, then over z by u.z
worley(p)   = sqrt(min over o ∈ {-1, 0, 1}³ of |o + hash3(floor(p) + o)·0.8 + 0.1 - fract(p)|²),
              starting from 8, loops z outer, then y, then x
sherpa(q, clump):
  a = worley(q·27), b = worley(q·43 + 7.1)
  clump: 0.8·smoothstep(0.95, 0.05, a)·(0.85 + 0.15·smoothstep(0.9, 0.2, b))
  else:  0.55·smoothstep(0.78, 0.12, a) + 0.25·(1 - smoothstep(0, 0.13, |a - 0.36|))
         + 0.3·smoothstep(0.7, 0.1, b)
```

`bead_eye(q, n, s, r)` reads the channels `eye_kind` and `blink`. With `tx = s·normalize(cross((0, 1, 0), n))`,
`ty = s·cross(n, tx)` and `l = (dot(q, tx), dot(q, ty), dot(q, n))`, and `E(v, radii)` the §3.2 ellipsoid:

| `eye_kind` | distance |
|---|---|
| 0 open, 3 wide | `E(l, (r, r·mix(1, 0.16, blink), r))` |
| 1 shut | `E(l, (r, 0.16r, r))` |
| 2 narrow | `E(l, (r, r·mix(0.45, 0.16, blink), r))` |
| 6 sleepy | `max(E(l - (0, -0.15r, 0), (1.12r, 0.9r, r)), l.y + 0.05r)` |
| 4 happy | `a = l.xy/r; a.y += 0.7·a.x²; d = segment(a, (-1.05, -0.25), (1.05, -0.25))`, then the arc below |
| 5 strain, other | `a = l.xy/r; a.y = |a.y|; d = segment(a, (1, 0.62), (-0.95, 0))`, then the arc below |

The arc: `e = ((d - 0.2)·r, |l.z| - 0.55r)`, distance `min(max(e.x, e.y), 0) + length(max(e, 0))`.

```
eye_dir(s, base, gain) = normalize(normalize(base ⊙ (s, 1, 1)) + (look.x·gain.x, look.y·gain.y, 0))
heart(v)       = v.x = |v.x|;
                 v.x + v.y > 1 ? length(v - (0.25, 0.75)) - sqrt(2)/4
                               : sqrt(min(dot2(v - (0, 1)), dot2(v - 0.5·max(v.x + v.y, 0)))) · sign(v.x - v.y)
segment(v, a, b) = length(pa - ba·h), pa = v - a, ba = b - a,
                   h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0, 1)
torus(q, R, r) = length(vec2(length(q.xz) - R, q.y)) - r
```

`hash3` and so `worley`, `sherpa` go through the platform's `sin` of large arguments, where libm
implementations differ by a few ulps that `fract(·43758.5)` magnifies; their fixture vectors use
`noise_tolerance` (5e-3) instead of 1e-5.
