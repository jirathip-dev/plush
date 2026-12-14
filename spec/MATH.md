# PlushSpec Maths & Lighting Reference (Schema v3)

Canonical mathematical contract for the Rust core (`plushspec`) and every host that draws or samples a plush.
Recipes and outfits are schema v3: the body itself is written in the body language of `BODY.md`, which
uses the formulas below. Any formula change requires bumping `schema_version` and updating the fixtures
(`sdf-conformance-v1.json` for §2–4 and the gait, `body-conformance-v2.json` for the body language and
§7). The core's conformance tests must match every fixture to `<= 1e-5` (§7's noise
vectors: `noise_tolerance`).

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
