# PlushSpec v3: the rig, poses and the body language

Schema v2 moves a character's whole body into its recipe. An engine holds no character: it reads the
rig, poses the skeleton, and compiles the recipe's body to its own shading language (WGSL, Metal) or
evaluates it on the CPU (the core, for the conformance fixtures; a host, for meshing).

## 1. The rig

One biped skeleton, posed by joint angles in degrees. A recipe's `rig` gives its rest offsets; the
frames are built exactly in this order (`t` translates, `r` rotates, `euler(x, y, z) = rx(x)·ry(y)·rz(z)`,
angles in degrees; `rx`, `ry`, `rz` are right-handed rotations about one axis):

```
figure   = t(0, pose.y, 0) · ry(pose.view)
figure   = t(lie.offset) · rz(lie.roll) · figure                        when pose.lie
hips     = figure · t(rig.hips) · euler(pose.lean, 0, pose.roll)
head     = hips · t(rig.head) · euler(pose.head) · ry(look.yaw) · rx(look.pitch)
arm.S    = hips · t(rig.shoulder ⊙ (s, 1, 1)) · euler(pose.arm.S[0], 0, pose.arm.S[1])
fore.S   = arm.S · t(0, -rig.upper_arm, 0) · rx(-pose.elbow.S)
leg.S    = figure · t(rig.hip_joint ⊙ (s, 1, 1)) · euler(pose.leg.S[0], 0, pose.leg.S[1])
shin.S   = leg.S · t(rig.knee) · rx(pose.knee.S)
shoe.S   = shin.S · t(rig.ankle) · euler(pose.ankle.S - pose.leg.S[0] - pose.knee.S, s · pose.splay, 0)
tail     = hips · t(rig.tail_root) · rx(pose.tail)
```

`S` is `L` (s = -1) or `R` (s = +1). Joint points: `arm_root.S = arm.S · rig.arm_root`,
`elbow.S = origin of fore.S`, `paw.S = fore.S · (0, -rig.forearm, 0)`, `tail0..tail3 = tail · rig.tail[i].xyz`
with radius `rig.tail[i].w`. `look.yaw` and `look.pitch` are the host's head turn in radians.

`rig.marks` names points on a bone: `{ "bone": B, "points": [[x, y, z]…], "scale": k }` places each
`k·point` through `B` (`hips`, `head`, or `leg`, `shin`, `shoe` for both sides, left points first; any
other bone is the figure). A mark with `directions` and `radii` instead gives, for s = -1 then +1, each
`hips/head · (normalize(dir ⊙ (s, 1, 1)) ⊙ radii)` on its bone. `paw`, `elbow`, `arm_root` and `tail`
are built-in marks. `rig.bound` lists mark names; the skeleton's bound points are their points in
that order.

## 2. Poses

A pose is `{ view, y, lean, roll, splay, head[3], armL[2], armR[2], legL[2], legR[2], ankleL, ankleR,
tail, elbowL, elbowR, kneeL, kneeR, squash, eyes, tongue, mouth, chalky, lie, label }`; every field is
optional and defaults to the stand (`view` 30, `splay` 22, `armL` [-52, -14], `armR` [-52, 14], `eyes`
"open", the rest 0 or false). A pose library is a `{ "name": pose }` file (`pose.schema.json`). Two poses
blend field by field (`a + (b - a)·t`); booleans and `eyes` take the nearer pose's value.

A **cycle** is up to three poses of one library: `name`, its `name.swing` and its `name.bob`. At phase `p`
(radians) each number is `n + (swing.n - n)·sin p + (bob.n - n)·cos p`, but `y` takes `|sin p|`, so a hop leaves
the ground on both halves. A key the library leaves out moves nothing, and the text and booleans are `name`'s.
`neutral-poses.poses.json` holds the neutral activities (`activity.*`) as cycles and the neutral
expressions (`expression.*`) as portrait stills, whose `eyes` and `mouth` an activity wears.

An **overlay** adds a gait (MATH.md §5) and idle life, `breath` and `sway` in [-1, 1], to a pose:
`y += pelvis_y_offset + 0.018·breath`, `roll += torso_roll + 1.8·sway`, `armL[0] += arm_l_swing`,
`armR[0] += arm_r_swing`, `tail += tail_yaw + 5·sway` (the gait's radians to degrees).

## 3. The body language

A recipe's `body` is evaluated at one point `p`, in the figure's own space (after the host's placement
and squash). It has `spaces`, an ordered `let` list and an ordered `parts` list.

**Spaces.** `"name": { "bone": B, "scale": k }` binds `name` to `inverse(B) · p / k` (`k` is required). `B` is one of `root` (the figure's own space, no transform), `hips`, `head`, `leg.S`, `shin.S`,
`shoe.S`. A space whose name holds `{side}` and whose bone holds `.{side}` is declared twice, `_L` and
`_R`.

**Lets.** Each entry is `[name, expression]`; a name may hold `{side}`, and the entry then expands to
the `L` entry followed by the `R` entry, with `{side}` replaced in the name and the expression. A later
entry may use any earlier name. An outfit's entry with an existing name replaces that entry in place.

**Parts.** Each part is `{ "material": m, "d": expression, "when": expression?, "layer": n }`; a recipe's part
always writes its `layer`, an outfit's may leave it out. The
figure's distance starts at 1e9 with no part; each part in order whose `when` holds (default true)
replaces it when its distance is strictly smaller, so the first of equal parts wins. The part that wins names the material. `materials` lists the recipe's material
names; a part's index in that list is the id an engine returns. `bound` is an optional list of extra
`[x, y, z]` points (figure space) a host adds to the rig's bound points.

**Expressions.** Floats and `vec2`/`vec3`. Literals: numbers (`0.18`, `-1`, `1e3`); `vec2(a, b)`,
`vec3(a, b, c)`. Operators: `+ - * /` (component-wise, a float broadcasts), unary `-`, comparisons
`< <= > >= == !=` (floats only), `&&`, `||`, `!`, and `c ? a : b`, which evaluates only the chosen
branch. Swizzles `.x .y .z .xy .xz .yz .yx .zy .xzy .yxz` and so on. Precedence is C's. Every engine
evaluates the tree as written: no reordering, no fusing, no constant folding that changes a result.

Functions (formulas in MATH.md §2–3 where named there):

| Function | Meaning |
|---|---|
| `abs min max clamp mix step smoothstep fract floor sqrt sin cos exp pow atan2 length dot cross normalize` | as in GLSL, component-wise where it applies |
| `smin(a, b, k)` | polynomial smooth union (MATH §2) |
| `ellipsoid(q, r)` | MATH §3.2 with `center` already subtracted |
| `round_cone(q, a, b, r1, r2)` | MATH §3.5 |
| `torus(q, R, r)` | `length(vec2(length(q.xz) - R, q.y)) - r` |
| `heart(v)` | the 2-D heart: `v.x = |v.x|`; `v.y + v.x > 1 ? length(v - (0.25, 0.75)) - √2/4 : sqrt(min(dot2(v - (0, 1)), dot2(v - 0.5·max(v.x + v.y, 0)))) · sign(v.x - v.y)` |
| `segment(v, a, b)` | 2-D distance from `v` to the segment `ab` |
| `vnoise(q)` `worley(q)` | MATH §7 value noise and Worley cell distance |
| `sherpa(q, clump)` | MATH §7 fleece pile: a curl height from `worley(q·27)` and `worley(q·43 + 7.1)` |
| `lin(c)` | `pow(c, 2.2)`, sRGB to linear |
| `bead_eye(q, n, s, r)` | a bead eye of radius `r` facing `n` on side `s`, in the pose's eye kind with the blink (MATH §7) |
| `eye_dir(s, base, look_gain)` | `normalize(normalize(base ⊙ (s, 1, 1)) + (look.x·gain.x, look.y·gain.y, 0))` |

Names available to every expression: `p`; the spaces; the lets; the joint points `arm_root_L`,
`elbow_L`, `paw_L` (and `_R`), `tail0`…`tail3` and `tail0_r`…`tail3_r`; the channels below; the
palette as `palette.fur`, `palette.belly`, `palette.inner_ear`, `palette.muzzle`, `palette.paw_pad`,
`palette.blush`, `palette.stitch`, `palette.shoe_upper`, `palette.shoe_sole`, `palette.shoe_accent`.

| Channel | From |
|---|---|
| `ear_L`, `ear_R`, `crest`, `blink` | the host's life: ear twitches, crest flutter, blink 0…1 |
| `eye_kind` | the pose's eyes: open 0, shut 1, narrow 2, wide 3, happy 4, strain 5, sleepy 6 |
| `mouth` | 0 none, 1 tongue, 2 open |
| `poke_at`, `poke` | a poke's point (figure space) and strength |
| `head_scale`, `fur_scale`, `eye_scale` | the host's size knobs (1 by default) |
| `blush_amount`, `blush_size` | blush strength and radius scale |
| `chalk_L`, `chalk_R` | chalk on each paw, 0…1 |
| `shoe_only`, `props` | 1 when the host draws one shoe only; 1 when the outfit's props are drawn |
| `look` | the eyes' look offset, `vec2` |

## 4. Paint

`paint` maps a material name to `{ "base": { … }, "let": [ … ], "rules": [ … ] }`. A surface has `alb`
(linear albedo, `vec3`), `spec`, `gloss`, `wrap`, `sheen` and `emit` (`vec3`), starting at `alb` 0.5,
`spec` 0, `gloss` 8, `wrap` 0, `sheen` 0, `emit` 0. Every material a file lists has a `base` that sets all
six, so a part's surface never shows these; a `base` field may read another only after setting it. The paint's
`let` entries are evaluated first (with `{side}` expansion, as in §3); then `base` sets its fields;
then each rule, in order, sets the fields it names when its `when` holds. Within one `base` or rule the
fields are set one at a time in the order `alb, spec, gloss, wrap, sheen, emit`, each seeing the ones
before it. A rule with `"sides": true` expands to an `L` rule then an `R` rule, with `{side}` replaced. An expression may read the
current `alb` and every body name. An outfit's rule with an existing `name` replaces it in place; a new
one is appended.

## 5. Outfits

An outfit may add `spaces`, `let` entries (replacing same-named ones), `parts` (inserted by `layer`, a
number; an outfit's part without one goes last; equal layers keep their order), `materials` (its own:
an outfit listing a material the recipe has is refused), `bound` points (appended) and `paint` (rules
replace by `name` or append; `base` fields replace; `let` entries append), set the shoe colours in
`palette`, and set `chalk` (0…1, the plush's chalk amount for the host). It still never sets a body colour, a rig offset or a voice.

## 6. Conformance

`fixtures/body-conformance-v2.json` lists points and the expected figure distance, winning part and
surface for the neutral plush (version 3, and version 2 converted as it is read) in fixed poses, and the skeleton's joints and marks; the core
evaluates the language on the CPU and matches to 1e-5 (relative above 1). `vnoise`, `worley` and `sherpa`
go through the platform's `sin` (MATH §7), so their own vectors match to `noise_tolerance` (5e-3). An engine that compiles the language is checked by its own renders.

## 7. Soft motion

A `.motion.json` file (`motion.schema.json`, version 1) holds what a simulation made of one soft thing: a plush, but also moss or a
carpet. A frame is a moment, `seconds` after the one before. It is whole by itself, so frames are read in any order and one at a time, and a
frame that says nothing leaves the thing just as its pose has it. All places and ways are those of the thing **at rest**: a dent is made
in the rest shape first, and the pose then bends what is left. So a dent goes along with a limb.

- **`moved`** is how far places of a grid have moved. A place `on = [i, j, k]` lies at `grain · [i, j, k]`. A place `p` between them has
  moved by the even mix of the eight around it: with `u = p / grain`, `c = floor(u)` and `t = u − c`,

  `moved(p) = Σ_{a,b,d ∈ {0,1}} w(t.x, a) · w(t.y, b) · w(t.z, d) · by[c + (a, b, d)]`, where `w(t, 0) = 1 − t` and `w(t, 1) = t`.

  A place that a frame does not name has moved by 0, and so has one that no signed 32-bit `i`, `j` or `k` can name. A frame that names
  one twice is refused.
- **`late`** is how much further than the pose the loose parts are turned: `ear_l`, `ear_r` and `tail`, each a unit quaternion
  `[x, y, z, w]` in the axes of its own joint, applied after the pose's own turn.
- **`marks`** are balls in which fibres are `pressed` flat or `wet`, each from 0 to 1. With `r` how far a root at rest is from `at`, in shares
  of `radius`, a mark counts `1 − smoothstep(0.5, 1, r)`. Of several, the one that presses a root most counts, and the one that wets it most.
  How far a pressed fibre has risen again is told by each frame's own `pressed`, not by the frames before.
  A frame may tell any number of them. A drawer that takes only so many takes the strongest, by the larger of `pressed` and `wet`, and of
  equals the first; it does so for every way it draws the thing.

Every number is finite as a 32-bit float, `seconds` and `grain` are over 0, and the steps `i`, `j` and `k` are signed 32-bit whole numbers
written as such: `1`, not `1.0`. A reader judges a number by the digits that the file has, before it rounds it to any count of bits, so
a `pressed` of `1.00000001`, `1.00000000000000001` or `-1e-400` is refused. What a reader refuses, a writer refuses too, so a file that was written can always be read.

`plushspec` reads and writes the file (`SoftMotion`), also through `serde`, and mixes the grid (`SoftField`). How skin and fibres take it is the drawer's.
