# The rig, poses and soft motion

A toy's body is described in one way: a pattern of `plush-sewn` (`docs/sewn-toys.md`). This file says how any figure's
rig is posed and how a soft thing's saved motion is read. `MATH.md` holds the units, the axes, the gait and the walk.

## 1. The rig

One biped skeleton, posed by joint angles in degrees. A figure's `rig` gives its rest offsets; the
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
`k·point` through `B` (`hips`, `head`, `leg`, `shin` or `shoe` for both sides, left points first, or one side as
`leg.L`; any other bone is the figure). A mark with `directions` and `radii` instead gives, for s = -1 then +1, each
`hips/head · (normalize(dir ⊙ (s, 1, 1)) ⊙ radii)` on its bone. `paw`, `elbow`, `arm_root` and `tail`
are built-in marks. `rig.bound` lists mark names; the skeleton's bound points are their points in
that order.

`rig-conformance-v1.json` holds the joints and marks of the neutral figure (`neutral-figure.json`) in library poses, and
`rig-kernel-conformance-v1.json` every bone and mark of a generic rig, worked out from this text.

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

An **overlay** adds a gait (MATH.md §2) and idle life, `breath` and `sway` in [-1, 1], to a pose:
`y += pelvis_y_offset + 0.018·breath`, `roll += torso_roll + 1.8·sway`, `armL[0] += arm_l_swing`,
`armR[0] += arm_r_swing`, `tail += tail_yaw + 5·sway` (the gait's radians to degrees).

## 3. Soft motion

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
